//! BN254 Groth16 verification for public inputs. Variable-time.
#[macro_use]
mod field;
mod constants;
pub mod fq;
pub mod fr;
pub mod g1;
pub mod g2;
pub mod pairing;
pub mod tower;

use fq::Fq;
use fr::Fr;
use g1::{G1, G1Affine};
use g2::{Fq2, G2Affine};
use pairing::{Lines, miller, valid_g1, valid_g2};
use tower::Fq12;

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn word(&mut self) -> Option<Fq> {
        let x = Fq::from_le_bytes(self.0.get(..32)?)?;
        self.0 = &self.0[32..];
        Some(x)
    }
    fn pair(&mut self) -> Option<Fq2> {
        Some(Fq2(self.word()?, self.word()?))
    }
    fn g1(&mut self) -> Option<G1Affine> {
        let p = G1Affine {
            x: self.word()?,
            y: self.word()?,
        };
        if valid_g1(p) { Some(p) } else { None }
    }
    fn g2(&mut self) -> Option<G2Affine> {
        let q = G2Affine {
            x: self.pair()?,
            y: self.pair()?,
        };
        if valid_g2(q) { Some(q) } else { None }
    }
}

/// Validated key. All fields stay private to preserve point checks.
pub struct VerificationKey {
    alpha: G1Affine,
    beta: G2Affine,
    gamma: G2Affine,
    delta: G2Affine,
    ic: Vec<G1Affine>,
}
impl VerificationKey {
    /// u32 LE public count, then alpha, beta, gamma, delta, IC[0..=count].
    /// Affine coordinates are 32-byte LE, real before imaginary.
    pub fn parse(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 516 {
            return None;
        }
        let n = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
        if (bytes.len() - 516) % 64 != 0 || (bytes.len() - 516) / 64 != n {
            return None;
        }
        let mut r = Reader(&bytes[4..]);
        let alpha = r.g1()?;
        let beta = r.g2()?;
        let gamma = r.g2()?;
        let delta = r.g2()?;
        let mut ic = Vec::with_capacity(n + 1);
        for _ in 0..=n {
            ic.push(r.g1()?);
        }
        Some(Self {
            alpha,
            beta,
            gamma,
            delta,
            ic,
        })
    }
    pub fn prepare(&self) -> PreparedKey {
        let beta = Lines::new(self.beta);
        PreparedKey {
            ic: self.ic.clone(),
            fixed: miller(&[(self.alpha, &beta)]),
            gamma: Lines::new(self.gamma),
            delta: Lines::new(self.delta),
        }
    }
}

fn inputs(ic: &[G1Affine], signals: &[u8], proof: &[u8]) -> Option<Equation> {
    if proof.len() != 256 || signals.len() != 32 * (ic.len() - 1) {
        return None;
    }
    let mut r = Reader(proof);
    let mut a = r.g1()?;
    a.y = -a.y;
    let b = r.g2()?;
    let c = r.g1()?;
    let mut public = ic[0].jacobian();
    for i in 1..ic.len() {
        let s = Fr::from_le_bytes(&signals[(i - 1) * 32..i * 32])?;
        public = public + ic[i].scale(s);
    }
    Some(Equation {
        a,
        b: Lines::new(b),
        c,
        public: public.to_affine(),
    })
}
struct Equation {
    a: G1Affine,
    b: Lines,
    c: G1Affine,
    public: G1Affine,
}

/// Packed LE public scalars and affine A || B || C. Rejects infinity.
pub fn verify(vk: &VerificationKey, public_signals: &[u8], proof: &[u8]) -> bool {
    let Some(e) = inputs(&vk.ic, public_signals, proof) else {
        return false;
    };
    miller(&[
        (e.a, &e.b),
        (e.public, &Lines::new(vk.gamma)),
        (e.c, &Lines::new(vk.delta)),
        (vk.alpha, &Lines::new(vk.beta)),
    ])
    .final_exponentiation()
        == Some(Fq12::ONE)
}

/// Owns the IC points, gamma/delta line tables and the fixed Miller value.
pub struct PreparedKey {
    ic: Vec<G1Affine>,
    fixed: Fq12,
    gamma: Lines,
    delta: Lines,
}
impl PreparedKey {
    pub fn verify(&self, signals: &[u8], proof: &[u8]) -> bool {
        let Some(e) = inputs(&self.ic, signals, proof) else {
            return false;
        };
        let f = miller(&[(e.a, &e.b), (e.public, &self.gamma), (e.c, &self.delta)]);
        (f * self.fixed).final_exponentiation() == Some(Fq12::ONE)
    }
}

/// One statement and its independent verifier-sampled weight.
pub struct BatchItem<'a> {
    pub signals: &'a [u8],
    pub proof: &'a [u8],
    pub weight: u128,
}

/// One key, one multi-Miller loop and one final exponent.
/// The caller MUST draw fresh independent uniform nonzero u128 weights
/// with a CSPRNG after fixing the whole batch. Predictable weights are unsound.
pub fn verify_batch(vk: &VerificationKey, items: &[BatchItem<'_>]) -> bool {
    if items.is_empty() {
        return false;
    }
    let mut pairs = Vec::new();
    let mut public = G1::identity();
    let mut c = G1::identity();
    let mut sum = Fr::ZERO;
    for item in items {
        if item.weight == 0 {
            return false;
        }
        let Some(e) = inputs(&vk.ic, item.signals, item.proof) else {
            return false;
        };
        let k = [item.weight as u64, (item.weight >> 64) as u64, 0, 0];
        let mut bytes = [0; 32];
        bytes[..16].copy_from_slice(&item.weight.to_le_bytes());
        let Some(s) = Fr::from_le_bytes(&bytes) else {
            return false;
        };
        sum = sum + s;
        public = public + e.public.scale_words(k);
        c = c + e.c.scale_words(k);
        pairs.push((e.a.scale_words(k).to_affine(), e.b));
    }
    let beta = Lines::new(vk.beta);
    let gamma = Lines::new(vk.gamma);
    let delta = Lines::new(vk.delta);
    let mut terms = Vec::new();
    for (a, b) in &pairs {
        terms.push((*a, b));
    }
    terms.push((vk.alpha.scale(sum).to_affine(), &beta));
    terms.push((public.to_affine(), &gamma));
    terms.push((c.to_affine(), &delta));
    miller(&terms).final_exponentiation() == Some(Fq12::ONE)
}
