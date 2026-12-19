//! Circom Poseidon, capacity element zero, with a dense specification.
use crate::Fr;
use crate::params::*;

#[inline]
fn fifth(x: Fr) -> Fr {
    x.square().square() * x
}

fn plain<const T: usize>(mut state: [Fr; T], c: &[Fr], m: &[Fr], partial: usize) -> Fr {
    for r in 0..partial + 8 {
        for j in 0..T {
            let x = state[j] + c[r * T + j];
            state[j] = if j == 0 || r < 4 || r >= partial + 4 {
                fifth(x)
            } else {
                x
            };
        }
        let mut next = [Fr::ZERO; T];
        for row in 0..T {
            let mut value = state[0] * m[row * T];
            for j in 1..T {
                value = value + state[j] * m[row * T + j];
            }
            next[row] = value;
        }
        state = next;
    }
    state[0]
}

/// Dense specification with the original constants in every round.
pub fn hash_plain(inputs: &[Fr]) -> Option<Fr> {
    match inputs {
        &[x] => Some(plain([Fr::ZERO, x], &C2, &M2, 56)),
        &[x, y] => Some(plain([Fr::ZERO, x, y], &C3, &M3, 57)),
        &[x, y, z] => Some(plain([Fr::ZERO, x, y, z], &C4, &M4, 56)),
        &[x, y, z, w] => Some(plain([Fr::ZERO, x, y, z, w], &C5, &M5, 60)),
        _ => None,
    }
}

fn mix<const T: usize>(state: &[Fr; T], m: &[Fr]) -> [Fr; T] {
    let mut next = [Fr::ZERO; T];
    for i in 0..T {
        next[i] = Fr::dot(state, &m[i * T..]);
    }
    next
}

fn permute<const T: usize>(
    mut state: [Fr; T],
    c: &[Fr],
    m: &[Fr],
    k: &[Fr],
    pre: &[Fr],
    sparse: &[Fr],
) -> Fr {
    for r in 0..4 {
        for j in 0..T {
            state[j] = fifth(state[j] + c[r * T + j]);
        }
        if r == 3 {
            // The first T compressed offsets precede the change of basis.
            for j in 0..T {
                state[j] = state[j] + k[j];
            }
            state = mix(&state, pre);
        } else {
            state = mix(&state, m);
        }
    }

    let partial = k.len() - T;
    for r in 0..partial {
        // Only the first row and column differ from the identity.
        let s = &sparse[r * (2 * T - 1)..];
        state[0] = fifth(state[0]) + k[T + r];
        let first = Fr::dot(&state, s);
        for j in 1..T {
            state[j] = state[j] + state[0] * s[T + j - 1];
        }
        state[0] = first;
    }

    // The first full round's constants were folded into the partial rounds.
    for r in 0..4 {
        for j in 0..T {
            if r != 0 {
                state[j] = state[j] + c[(4 + partial + r) * T + j];
            }
            state[j] = fifth(state[j]);
        }
        if r == 3 {
            return Fr::dot(&state, m);
        }
        state = mix(&state, m);
    }
    state[0]
}

pub fn hash1(x: Fr) -> Fr {
    permute([Fr::ZERO, x], &C2, &M2, &K2, &P2, &S2)
}
pub fn hash2(x: Fr, y: Fr) -> Fr {
    permute([Fr::ZERO, x, y], &C3, &M3, &K3, &P3, &S3)
}
pub fn hash3(x: Fr, y: Fr, z: Fr) -> Fr {
    permute([Fr::ZERO, x, y, z], &C4, &M4, &K4, &P4, &S4)
}
pub fn hash4(x: Fr, y: Fr, z: Fr, w: Fr) -> Fr {
    permute([Fr::ZERO, x, y, z, w], &C5, &M5, &K5, &P5, &S5)
}

pub fn hash(inputs: &[Fr]) -> Option<Fr> {
    match inputs.len() {
        1 => Some(hash1(inputs[0])),
        2 => Some(hash2(inputs[0], inputs[1])),
        3 => Some(hash3(inputs[0], inputs[1], inputs[2])),
        4 => Some(hash4(inputs[0], inputs[1], inputs[2], inputs[3])),
        _ => None,
    }
}

pub fn hash_decimal(inputs: &[&str]) -> Option<Fr> {
    if inputs.len() > 4 {
        return None;
    }
    let mut state = [Fr::ZERO; 4];
    for i in 0..inputs.len() {
        state[i] = Fr::from_decimal(inputs[i])?;
    }
    hash(&state[..inputs.len()])
}

pub fn poseidon_hash_string(inputs: &[&str]) -> Option<String> {
    Some(hash_decimal(inputs)?.to_decimal())
}

/// Decimal API with caller-owned output storage for repeated hashing.
pub fn hash_decimal_into<'a>(inputs: &[&str], output: &'a mut [u8; 77]) -> Option<&'a str> {
    Some(hash_decimal(inputs)?.write_decimal(output))
}
