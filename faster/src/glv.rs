// BN254 G1. Constants and the choice of cube root are reproducible
// with tools/glv.py. For lambda = a/b mod r, (a,-b), (b,c) span the
// kernel of (u,v) -> u + lambda*v, since a*c + b*b = r and c=a+b.
use crate::{fq::Fq, g1::G1Affine, prove::Scalar};
const A: u128 = 9931322734385697763;
const B: u128 = 147946756881789319000765030803803410728;
const C: u128 = A + B;

// Round k * floor(2^320*d/r) / 2^320. For k < r each rounding error
// is < 0.5 + 2^-64. Thus both components are smaller in absolute
// value than 0.51*(B+C) < 2^127.
fn nearest(k: Scalar, reciprocal: [u64; 4]) -> u128 {
    let mut t = [0u64; 8];
    for i in 0..4 {
        let mut carry = 0;
        for j in 0..4 {
            let x = k[i] as u128 * reciprocal[j] as u128 + t[i + j] as u128 + carry;
            t[i + j] = x as u64;
            carry = x >> 64;
        }
        t[i + 4] = carry as u64;
    }
    let high = t[5] as u128 | ((t[6] as u128) << 64);
    high.wrapping_add((t[4] >> 63) as u128)
}
pub(crate) fn split(k: Scalar) -> [i128; 2] {
    let x = nearest(k, RECIP_C);
    let y = nearest(k, RECIP_B);
    // The result fits signed 128 bits, so keeping low halves is exact.
    let low = k[0] as u128 | ((k[1] as u128) << 64);
    [
        low.wrapping_sub(x.wrapping_mul(A))
            .wrapping_sub(y.wrapping_mul(B)) as i128,
        x.wrapping_mul(B).wrapping_sub(y.wrapping_mul(C)) as i128,
    ]
}

pub(crate) fn phi(p: G1Affine) -> G1Affine {
    G1Affine {
        x: p.x * Fq::BETA,
        y: p.y,
    }
}
const RECIP_B: [u64; 4] = [
    0xa5e38cfb5eaa26d9,
    0x7a7bd9d4391eb18d,
    0x4ccef014a773d2cf,
    2,
];
const RECIP_C: [u64; 4] = [
    0x149d540fd5e495cc,
    0x5398fd0300ff6565,
    0x4ccef014a773d2d2,
    2,
];

use crate::{fr::Fr, g1::G1, msm::Msm};

/// Signed 127-bit GLV components for a G1 query. Accept canonical
/// scalar integers only, unlike the general 256-bit Pippenger routine.
pub fn msm(bases: &[G1Affine], k: &[Scalar]) -> Option<G1> {
    if bases.len() != k.len() {
        return None;
    }
    let capacity = k.len().checked_mul(2)?;
    let mut points = Vec::with_capacity(capacity);
    let mut words = Vec::with_capacity(capacity);
    for i in 0..k.len() {
        if !crate::field::diff(k[i], Fr::MODULUS).1 {
            return None;
        }
        if bases[i].is_identity() || k[i] == [0; 4] {
            continue;
        }
        let pair = split(k[i]);
        for (j, &x) in pair.iter().enumerate() {
            if x == 0 {
                continue;
            }
            let mut p = if j == 0 { bases[i] } else { phi(bases[i]) };
            if x < 0 {
                p.y = -p.y
            }
            let d = x.unsigned_abs();
            points.push(p);
            words.push([d as u64, (d >> 64) as u64, 0, 0]);
        }
    }
    Some(Msm::new(&points, &words)?.short())
}
