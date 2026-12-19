// WKEY v1, BN254 Groth16 proving data only. The caller authenticates the
// entire file before parsing. The two expected IDs come from trusted metadata.
use crate::{
    binary::{Parsed, Reader},
    fq::Fq,
    fr::Fr,
    g1::{Affine, Coordinate, G1Affine},
    g2::{Fq2, G2Affine},
    zkey::{Coeff, ZKey},
};

const MAGIC: &[u8] = b"wkey\x01\0\0\0";
pub type Ids = [u8; 64];

fn put1(buf: &mut Vec<u8>, p: G1Affine) {
    buf.extend_from_slice(&p.x.to_montgomery());
    buf.extend_from_slice(&p.y.to_montgomery());
}
fn put2(buf: &mut Vec<u8>, p: G2Affine) {
    for f in [p.x.0, p.x.1, p.y.0, p.y.1] {
        buf.extend_from_slice(&f.to_montgomery());
    }
}

fn pack<F: Coordinate>(buf: &mut Vec<u8>, table: &[Affine<F>], put: fn(&mut Vec<u8>, Affine<F>)) {
    let mut mask = vec![0u8; table.len().div_ceil(8)];
    for (i, p) in table.iter().enumerate() {
        if !p.is_identity() {
            mask[i / 8] |= 1 << (i % 8);
        }
    }
    buf.extend_from_slice(&mask);
    for &p in table {
        if !p.is_identity() {
            put(buf, p);
        }
    }
}

fn dimensions(n: usize, public: usize, domain: usize, count: usize) -> Parsed<()> {
    if n > 65536 || public >= n || !domain.is_power_of_two() || domain > 65536 || count > 1_000_000
    {
        return Err("unsupported wkey dimensions");
    }
    Ok(())
}

pub fn encode(k: &ZKey, ids: &Ids) -> Parsed<Vec<u8>> {
    dimensions(k.variables(), k.public, k.domain_size(), k.coeffs.len())?;
    let mut buf = MAGIC.to_vec();
    buf.extend_from_slice(ids);
    let mut dict = Vec::new();
    let mut entries = Vec::new();
    for c in &k.coeffs {
        let mut index = 0;
        while index < dict.len() && dict[index] != c.value {
            index += 1;
        }
        if index >= 128 {
            return Err("coefficient dictionary full");
        }
        if index == dict.len() {
            dict.push(c.value);
        }
        entries.push((index as u8) << 1 | c.matrix as u8);
        entries.extend_from_slice(&(c.row as u16).to_le_bytes());
        entries.extend_from_slice(&(c.signal as u16).to_le_bytes());
    }
    for n in [
        k.variables(),
        k.public,
        k.domain_size(),
        k.coeffs.len(),
        dict.len(),
    ] {
        buf.extend_from_slice(&(n as u32).to_le_bytes());
    }
    put1(&mut buf, k.alpha);
    put1(&mut buf, k.beta1);
    put2(&mut buf, k.beta2);
    put1(&mut buf, k.delta1);
    put2(&mut buf, k.delta2);
    for v in dict {
        buf.extend_from_slice(&v.to_montgomery());
    }
    buf.extend_from_slice(&entries);
    pack(&mut buf, &k.a, put1);
    pack(&mut buf, &k.b1, put1);
    pack(&mut buf, &k.b2, put2);
    pack(&mut buf, &k.c, put1);
    pack(&mut buf, &k.h, put1);
    Ok(buf)
}

fn fq(r: &mut Reader<'_>) -> Parsed<Fq> {
    Fq::from_montgomery(r.take(32)?).ok_or("noncanonical Fq")
}
fn g1(r: &mut Reader<'_>) -> Parsed<G1Affine> {
    Ok(Affine {
        x: fq(r)?,
        y: fq(r)?,
    })
}
fn g2(r: &mut Reader<'_>) -> Parsed<G2Affine> {
    Ok(Affine {
        x: Fq2(fq(r)?, fq(r)?),
        y: Fq2(fq(r)?, fq(r)?),
    })
}
fn unpack<F: Coordinate>(
    r: &mut Reader<'_>,
    n: usize,
    read: fn(&mut Reader<'_>) -> Parsed<Affine<F>>,
) -> Parsed<Vec<Affine<F>>> {
    let mask = r.take(n.div_ceil(8))?;
    if n % 8 != 0 && mask[n / 8] >> (n % 8) != 0 {
        return Err("nonzero padding");
    }
    let mut points = Vec::with_capacity(n);
    for i in 0..n {
        if mask[i / 8] & (1 << (i % 8)) == 0 {
            points.push(Affine::identity());
        } else {
            let point = read(r)?;
            if point.is_identity() {
                return Err("explicit infinity");
            }
            points.push(point);
        }
    }
    Ok(points)
}

pub fn parse(bytes: &[u8], expected: &Ids) -> Parsed<ZKey> {
    let mut r = Reader(bytes);
    if r.take(8)? != MAGIC || r.take(64)? != expected {
        return Err("wrong wkey version or identity");
    }
    let n = r.count()?;
    let public = r.count()?;
    let domain = r.count()?;
    let count = r.count()?;
    dimensions(n, public, domain, count)?;
    let d = r.count()?;
    if d > 128 || d > count {
        return Err("invalid dictionary size");
    }
    let alpha = g1(&mut r)?;
    let beta1 = g1(&mut r)?;
    let beta2 = g2(&mut r)?;
    let delta1 = g1(&mut r)?;
    let delta2 = g2(&mut r)?;
    let mut dict = Vec::with_capacity(d);
    for _ in 0..d {
        dict.push(Fr::from_montgomery(r.take(32)?).ok_or("invalid coefficient")?);
    }
    let entries = r.take(count * 5)?;
    let mut coeffs = Vec::with_capacity(count);
    for e in entries.chunks_exact(5) {
        let matrix = (e[0] & 1) as usize;
        let value = *dict
            .get((e[0] >> 1) as usize)
            .ok_or("bad dictionary index")?;
        let row = u16::from_le_bytes([e[1], e[2]]) as usize;
        let signal = u16::from_le_bytes([e[3], e[4]]) as usize;
        if row >= domain || signal >= n {
            return Err("invalid term");
        }
        coeffs.push(Coeff {
            matrix,
            row,
            signal,
            value,
        });
    }
    // The original type includes verification-only fields. Leave them empty.
    let k = ZKey {
        public,
        alpha,
        beta1,
        beta2,
        delta1,
        delta2,
        coeffs,
        gamma: G2Affine::identity(),
        ic: Vec::new(),
        a: unpack(&mut r, n, g1)?,
        b1: unpack(&mut r, n, g1)?,
        b2: unpack(&mut r, n, g2)?,
        c: unpack(&mut r, n - public - 1, g1)?,
        h: unpack(&mut r, domain, g1)?,
    };
    r.size(0, 1)?;
    Ok(k)
}
