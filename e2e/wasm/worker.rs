// Worker messages use canonical little-endian H scalars and Montgomery
// coordinates. All worker instances and the JS coordinator must be trusted.
use super::{Fr, STATE, State, prove};
use wisp_groth16::{
    fq::Fq,
    g1::G1,
    g2::{Fq2, G2},
    ntt::odd_coset,
    prove::{Queries, Scalar, Window},
};

fn export(f: impl FnOnce(&mut State) -> Option<Vec<u8>>) -> *const u8 {
    STATE.with_borrow_mut(|state| {
        let Some(bytes) = f(state) else {
            return std::ptr::null();
        };
        state.output = bytes;
        state.output.as_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn coset(index: usize) -> *const u8 {
    export(|state| {
        let (key, w) = state.parsed.as_ref()?;
        let mut abc = prove::evaluations(key, w).ok()?;
        let v = abc.get_mut(index)?;
        odd_coset(v).ok()?;
        Some(v.iter().flat_map(|x| x.to_montgomery()).collect())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn make_h() -> *const u8 {
    export(|state| {
        let n = state.parsed.as_ref()?.0.domain_size();
        let mut abc = [Vec::new(), Vec::new(), Vec::new()];
        for (v, bytes) in abc.iter_mut().zip(&state.slots[4..7]) {
            if bytes.len() != n.checked_mul(32)? {
                return None;
            }
            for chunk in bytes.as_chunks::<32>().0 {
                v.push(Fr::from_montgomery(chunk)?)
            }
        }
        let h = prove::h_scalars(&abc).ok()?;
        Some(h.into_iter().flatten().flat_map(u64::to_le_bytes).collect())
    })
}

fn read_h(bytes: &[u8]) -> Option<Vec<Scalar>> {
    let (chunks, tail) = bytes.as_chunks::<32>();
    if !tail.is_empty() {
        return None;
    }
    let mut h = Vec::with_capacity(chunks.len());
    for bytes in chunks {
        let words: &[[u8; 8]; 4] = bytes.as_chunks::<8>().0.try_into().ok()?;
        h.push(words.map(u64::from_le_bytes));
    }
    Some(h)
}

// One tag followed by six field elements. Pad the shorter G1 record.
const RECORD: usize = 193;
fn encode(value: Window, out: &mut Vec<u8>) {
    let fields = match value {
        Window::Base(p) => {
            out.push(1);
            [p.x, p.y, p.z, Fq::ZERO, Fq::ZERO, Fq::ZERO]
        }
        Window::Extension(p) => {
            out.push(2);
            [p.x.0, p.x.1, p.y.0, p.y.1, p.z.0, p.z.1]
        }
    };
    for f in fields {
        out.extend_from_slice(&f.to_montgomery());
    }
}

fn decode(bytes: &[u8; RECORD]) -> Option<Window> {
    let mut fields = [Fq::ZERO; 6];
    for (f, b) in fields.iter_mut().zip(bytes[1..].as_chunks::<32>().0) {
        *f = Fq::from_montgomery(b)?;
    }
    let [a, b, c, d, e, f] = fields;
    match bytes[0] {
        1 => Some(Window::Base(G1 { x: a, y: b, z: c })),
        2 => Some(Window::Extension(G2 {
            x: Fq2(a, b),
            y: Fq2(c, d),
            z: Fq2(e, f),
        })),
        _ => None,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn stripe(table: usize, id: usize, count: usize) -> *const u8 {
    export(|state| {
        let (key, w) = state.parsed.as_ref()?;
        let h = if table == 0 {
            read_h(&state.slots[4])?
        } else {
            Vec::new()
        };
        let windows = wisp_groth16::jobs::part(key, w, &h, table, id, count)?;
        // Include a status byte so an empty stripe still returns data.
        let mut out = vec![1];
        for window in windows {
            encode(window, &mut out);
        }
        Some(out)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn finish() -> *const u8 {
    STATE
        .with_borrow_mut(|state| {
            let (r, s) = state.blinders(2, 3)?;
            let (key, w) = state.parsed.as_ref()?;
            let h = read_h(&state.slots[4])?;
            let k = prove::scalars(w);
            let queries = Queries::new(key, &k, &h).ok()?;
            let (records, tail) = state.slots[5].as_chunks::<RECORD>();
            if !tail.is_empty() {
                return None;
            }
            let results = records.iter().map(decode).collect::<Option<Vec<_>>>()?;
            let p = queries.finish(key, w, r, s, &results).ok()?;
            Some(state.emit(p))
        })
        .unwrap_or(std::ptr::null())
}
