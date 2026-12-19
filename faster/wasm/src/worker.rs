// Worker messages use canonical little-endian H scalars and Montgomery
// coordinates. All worker instances and the JS coordinator must be trusted.
use super::{Fr, STATE, State, prove};
use wisp_groth16::{
    fq::Fq,
    g1::G1,
    g2::{Fq2, G2},
    ntt::{CosetPlan, odd_coset},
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
        if let Some(plan) = &state.plan {
            plan.transform(v).ok()?
        } else {
            odd_coset(v).ok()?
        }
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
pub extern "C" fn windows(id: usize, count: usize) -> *const u8 {
    export(|state| {
        if id >= count {
            return None;
        }
        let (key, w) = state.parsed.as_ref()?;
        let h = read_h(&state.slots[4])?;
        let k = prove::scalars(w);
        let queries = Queries::new(key, &k, &h).ok()?;
        let mut out = Vec::new();
        for i in (id..queries.count()).step_by(count) {
            encode(queries.run(i), &mut out);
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

#[unsafe(no_mangle)]
pub extern "C" fn load_part(id: usize, count: usize, plan: bool) -> usize {
    STATE
        .with_borrow_mut(|state| {
            state.parsed = None;
            state.plan = None;
            #[cfg(feature = "split")]
            {
                state.half = None;
            }
            let key = super::zkey::parse_part(&state.slots[0], id, count).ok()?;
            state.slots[0] = Vec::new();
            if plan {
                state.plan = Some(CosetPlan::new(key.domain_size()).ok()?)
            }
            state.parsed = Some((key, Vec::new()));
            Some(1)
        })
        .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn set_witness() -> usize {
    STATE
        .with_borrow_mut(|state| {
            let (key, w) = state.parsed.as_mut()?;
            w.clear();
            state.k.clear();
            state.h.clear();
            *w = super::wtns::parse(&state.slots[1]).ok()?;
            if w.len() != key.variables() || w[0] != Fr::ONE {
                return None;
            }
            state.k = prove::scalars(w);
            Some(1)
        })
        .unwrap_or(0)
}

#[unsafe(no_mangle)]
pub extern "C" fn stripe(group: usize, id: usize, total: usize) -> *const u8 {
    export(|state| {
        let (key, _) = state.parsed.as_ref()?;
        if group == 0 && state.h.is_empty() {
            state.h = read_h(&state.slots[4])?;
        }
        let points = prove::stripe(key, &state.k, &state.h, group, id, total)?;
        let mut bytes = vec![1];
        for p in points {
            encode(p, &mut bytes)
        }
        Some(bytes)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn part() -> *const u8 {
    export(|state| {
        let key = &state.parsed.as_ref()?.0;
        let q = prove::chunk(key, &state.k, &read_h(&state.slots[4])?)?;
        let mut bytes = Vec::new();
        for p in [q.a, q.b1, q.c, q.h] {
            encode(Window::Base(p), &mut bytes)
        }
        encode(Window::Extension(q.b2), &mut bytes);
        Some(bytes)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn merge() -> *const u8 {
    STATE
        .with_borrow_mut(|state| {
            let (key, w) = state.parsed.as_ref()?;
            let (r, s) = state.blinders(2, 3)?;
            let (records, tail) = state.slots[5].as_chunks::<RECORD>();
            if records.is_empty() || !tail.is_empty() || records.len() % 5 != 0 {
                return None;
            }
            let mut g = [G1::identity(); 4];
            let mut b2 = G2::identity();
            for part in records.as_chunks::<5>().0 {
                for i in 0..4 {
                    let Window::Base(p) = decode(&part[i])? else {
                        return None;
                    };
                    g[i] = g[i] + p;
                }
                let Window::Extension(p) = decode(&part[4])? else {
                    return None;
                };
                b2 = b2 + p;
            }
            let [a, b1, c, h] = g;
            let proof = prove::finish(key, w, r, s, prove::Sums { a, b1, b2, c, h }).ok()?;
            Some(state.emit(proof))
        })
        .unwrap_or(std::ptr::null())
}

#[cfg(feature = "split")]
#[unsafe(no_mangle)]
pub extern "C" fn split_coset(stage: usize, index: usize) -> *const u8 {
    export(|state| {
        let (key, w) = state.parsed.as_ref()?;
        let n = key.domain_size();
        if !(2..1 << 28).contains(&n) {
            return None;
        }
        let mut v = if stage == 0 {
            let mut abc = prove::evaluations(key, w).ok()?;
            std::mem::take(abc.get_mut(index)?)
        } else {
            let (words, tail) = state.slots[7].as_chunks::<32>();
            if !tail.is_empty() {
                return None;
            }
            let mut v = Vec::with_capacity(words.len());
            for value in words {
                v.push(Fr::from_montgomery(value)?)
            }
            v
        };
        match stage {
            0 => state.plan.as_ref()?.open(&mut v).ok()?,
            1 => {
                if state.half.is_none() {
                    state.half = Some(CosetPlan::new(n / 2).ok()?)
                }
                state.half.as_ref()?.transform(&mut v).ok()?;
            }
            2 => state.plan.as_ref()?.close(&mut v).ok()?,
            _ => return None,
        }
        Some(v.iter().flat_map(|f| f.to_montgomery()).collect())
    })
}
