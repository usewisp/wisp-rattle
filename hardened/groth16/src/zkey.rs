// The proving key is trusted. Check structure and encodings here, without
// validating the setup, curve equations or subgroup membership.
use crate::{
    binary::{Parsed, Reader, sections},
    fq::Fq,
    fr::Fr,
    g1::G1Affine,
    g2::{Fq2, G2Affine},
};

pub(crate) struct Coeff {
    pub matrix: usize,
    pub row: usize,
    pub signal: usize,
    pub value: Fr,
}
pub struct ZKey {
    pub(crate) public: usize,
    pub(crate) alpha: G1Affine,
    pub(crate) beta1: G1Affine,
    pub(crate) beta2: G2Affine,
    pub(crate) gamma: G2Affine,
    pub(crate) delta1: G1Affine,
    pub(crate) delta2: G2Affine,
    pub(crate) ic: Vec<G1Affine>,
    pub(crate) coeffs: Vec<Coeff>,
    pub(crate) a: Vec<G1Affine>,
    pub(crate) b1: Vec<G1Affine>,
    pub(crate) b2: Vec<G2Affine>,
    pub(crate) c: Vec<G1Affine>,
    pub(crate) h: Vec<G1Affine>,
}
impl ZKey {
    pub fn variables(&self) -> usize {
        self.a.len()
    }
    pub fn public_count(&self) -> usize {
        self.public
    }
    pub fn domain_size(&self) -> usize {
        self.h.len()
    }
    pub fn ic(&self) -> &[G1Affine] {
        &self.ic
    }
    pub fn gamma(&self) -> G2Affine {
        self.gamma
    }
    pub fn coefficient_count(&self) -> usize {
        self.coeffs.len()
    }
    pub fn query_counts(&self) -> [usize; 5] {
        [
            self.a.len(),
            self.b1.len(),
            self.b2.len(),
            self.c.len(),
            self.h.len(),
        ]
    }
}
fn fq(r: &mut Reader<'_>) -> Parsed<Fq> {
    Fq::from_montgomery(r.take(32)?).ok_or("noncanonical coordinate")
}
fn g1(r: &mut Reader<'_>) -> Parsed<G1Affine> {
    Ok(G1Affine {
        x: fq(r)?,
        y: fq(r)?,
    })
}
fn g2(r: &mut Reader<'_>) -> Parsed<G2Affine> {
    Ok(G2Affine {
        x: Fq2(fq(r)?, fq(r)?),
        y: Fq2(fq(r)?, fq(r)?),
    })
}
fn points(data: &[u8], n: usize) -> Parsed<Vec<G1Affine>> {
    let mut r = Reader(data);
    r.size(n, 64)?;
    let mut v = Vec::with_capacity(n);
    for _ in 0..n {
        v.push(g1(&mut r)?);
    }
    Ok(v)
}

pub fn parse(bytes: &[u8]) -> Parsed<ZKey> {
    let s = sections(bytes, b"zkey", 9)?;
    if s[1] != 1u32.to_le_bytes() {
        return Err("expected Groth16");
    }
    let mut header = Reader(s[2]);
    header.modulus(Fq::MODULUS)?;
    header.modulus(Fr::MODULUS)?;
    let n = header.count()?;
    let public = header.count()?;
    let domain = header.count()?;
    if public >= n || !domain.is_power_of_two() || domain > 1 << 28 {
        return Err("invalid circuit dimensions");
    }
    let alpha = g1(&mut header)?;
    let beta1 = g1(&mut header)?;
    let beta2 = g2(&mut header)?;
    let gamma = g2(&mut header)?;
    let delta1 = g1(&mut header)?;
    let delta2 = g2(&mut header)?;
    header.size(0, 1)?;
    let mut r = Reader(s[4]);
    let count = r.count()?;
    r.size(count, 44)?;
    let mut coeffs = Vec::new();
    coeffs
        .try_reserve_exact(count)
        .map_err(|_| "coefficient capacity")?;
    for _ in 0..count {
        let matrix = r.count()?;
        let row = r.count()?;
        let signal = r.count()?;
        if matrix > 1 || row >= domain || signal >= n {
            return Err("invalid coefficient index");
        }
        // Section 4 stores c*R². One Montgomery reduction leaves c*R.
        let value = Fr::from_r2(r.take(32)?).ok_or("noncanonical coefficient")?;
        coeffs.push(Coeff {
            matrix,
            row,
            signal,
            value,
        });
    }
    let mut r = Reader(s[7]);
    r.size(n, 128)?;
    let mut b2 = Vec::with_capacity(n);
    for _ in 0..n {
        b2.push(g2(&mut r)?);
    }
    Ok(ZKey {
        public,
        alpha,
        beta1,
        beta2,
        gamma,
        delta1,
        delta2,
        ic: points(s[3], public + 1)?,
        coeffs,
        a: points(s[5], n)?,
        b1: points(s[6], n)?,
        b2,
        c: points(s[8], n - public - 1)?,
        h: points(s[9], domain)?,
    })
}
