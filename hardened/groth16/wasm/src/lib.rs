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
    parsed: Option<(ZKey, Vec<Fr>)>,
    output: Vec<u8>,
    public: Vec<u8>,
}

thread_local! { static STATE: RefCell<State> = RefCell::new(State::default()); }

#[unsafe(no_mangle)]
pub extern "C" fn reserve(slot: usize, len: usize) -> *mut u8 {
    STATE.with_borrow_mut(|state| {
        let Some(buf) = state.slots.get_mut(slot) else {
            return std::ptr::null_mut();
        };
        buf.fill(0);
        if buf
            .try_reserve_exact(len.saturating_sub(buf.len()))
            .is_err()
        {
            return std::ptr::null_mut();
        }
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
    fn clear_parsed(&mut self) {
        if let Some((_, w)) = &mut self.parsed {
            w.fill(Fr::ZERO);
            std::hint::black_box(w);
        }
        self.parsed = None;
        self.output.fill(0);
        self.output.clear();
        self.public.clear();
    }
    fn load(&mut self, z: usize, w: usize) -> Option<()> {
        self.clear_parsed();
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
            let p = prove::prove(key, witness, r, s).ok()?;
            Some(state.emit(p))
        })
        .unwrap_or(std::ptr::null())
}
mod worker;

#[unsafe(no_mangle)]
pub extern "C" fn clear() {
    STATE.with_borrow_mut(|s| {
        s.clear_parsed();
        for slot in &mut s.slots {
            slot.fill(0);
            slot.clear();
        }
        std::hint::black_box(&s.slots);
    })
}
