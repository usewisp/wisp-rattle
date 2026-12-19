// One private set of buffers per instance. The host writes only into the
// allocation returned by reserve and copies results before the next call.
use std::cell::RefCell;
use wisp_groth16::{
    fr::Fr,
    prove::{self, Proof},
    wtns,
    zkey::{self, ZKey},
};

#[derive(Default)]
struct State {
    slots: [Vec<u8>; 8],
    #[cfg(feature = "split")]
    half: Option<wisp_groth16::ntt::CosetPlan>,
    plan: Option<wisp_groth16::ntt::CosetPlan>,
    k: Vec<prove::Scalar>,
    h: Vec<prove::Scalar>,
    parsed: Option<(ZKey, Vec<Fr>)>,
    output: Vec<u8>,
    public: Vec<u8>,
}

thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }

#[unsafe(no_mangle)]
pub extern "C" fn reserve(slot: usize, len: usize) -> *mut u8 {
    STATE.with_borrow_mut(|state| {
        let buf = &mut state.slots[slot];
        buf.resize(len, 0);
        buf.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn output_len() -> usize {
    STATE.with_borrow(|state| state.output.len())
}
#[unsafe(no_mangle)]
pub extern "C" fn public_ptr() -> *const u8 {
    STATE.with_borrow(|state| state.public.as_ptr())
}
#[unsafe(no_mangle)]
pub extern "C" fn public_len() -> usize {
    STATE.with_borrow(|state| state.public.len())
}

impl State {
    fn load(&mut self, z: usize, w: usize) -> Option<()> {
        self.parsed = None;
        self.plan = None;
        self.parsed = Some((
            zkey::parse(self.slots.get(z)?).ok()?,
            wtns::parse(self.slots.get(w)?).ok()?,
        ));
        Some(())
    }
    fn blinders(&self, r: usize, s: usize) -> Option<(Fr, Fr)> {
        Some((
            Fr::from_le_bytes(self.slots.get(r)?)?,
            Fr::from_le_bytes(self.slots.get(s)?)?,
        ))
    }
    fn emit(&mut self, p: Proof) -> *const u8 {
        self.public = p.public_json().into_bytes();
        self.output = p.proof_json().into_bytes();
        self.output.as_ptr()
    }
}

// Arguments are handles to the byte buffers filled by the host.
// A null pointer denotes invalid input. Separate parse and compute calls
// allow reusing the input and isolating parsing in the benchmark.
#[unsafe(no_mangle)]
pub extern "C" fn prove(z: usize, w: usize, r: usize, s: usize) -> *const u8 {
    if prepare(z, w) == 0 {
        return std::ptr::null();
    }
    compute(r, s)
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare(z: usize, w: usize) -> u32 {
    STATE.with_borrow_mut(|state| state.load(z, w).is_some() as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn compute(r: usize, s: usize) -> *const u8 {
    STATE
        .with_borrow_mut(|state| {
            let (r, s) = state.blinders(r, s)?;
            let (key, witness) = state.parsed.as_ref()?;
            let p = if let Some(plan) = &state.plan {
                prove::planned(key, witness, r, s, plan)
            } else {
                prove::prove(key, witness, r, s)
            }
            .ok()?;
            Some(state.emit(p))
        })
        .unwrap_or(std::ptr::null())
}
mod worker;

#[unsafe(no_mangle)]
pub extern "C" fn tables(layout: usize, cached: bool) -> u32 {
    STATE.with_borrow_mut(|state| {
        let Some((z, w)) = state.parsed.take() else {
            return 0;
        };
        let cache = if cached {
            Some(&state.slots[7][..])
        } else {
            None
        };
        let Some(z) = z.prepare_tables(layout, cache) else {
            return 0;
        };
        state.parsed = Some((z, w));
        1
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn dump_tables() -> *const u8 {
    STATE.with_borrow_mut(|state| {
        state.output = state.parsed.as_ref().unwrap().0.table_bytes();
        state.output.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn micro(n: usize, kind: u32) -> u64 {
    use wisp_groth16::fq::Fq;
    let mut a = Fq::from_u64(n as u64);
    let b = a.square() + Fq::ONE;
    if kind == 2 {
        let mut x = Fr::from_u64(n as u64);
        let y = x.square() + Fr::ONE;
        for _ in 0..n {
            x = x * y
        }
        return x.limbs()[0];
    }
    if kind == 0 {
        for _ in 0..n {
            a = a * b
        }
    } else {
        for _ in 0..n {
            a = a.square()
        }
    }
    a.limbs()[0]
}
