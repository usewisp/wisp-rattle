use crate::{
    binary::{Parsed, Reader, sections},
    fr::Fr,
};

pub fn parse(bytes: &[u8]) -> Parsed<Vec<Fr>> {
    let s = sections(bytes, b"wtns", 2)?;
    let mut h = Reader(s[1]);
    h.modulus(Fr::MODULUS)?;
    let n = h.count()?;
    h.size(0, 1)?;
    let mut data = Reader(s[2]);
    data.size(n, 32)?;
    let mut witness = Vec::with_capacity(n);
    for _ in 0..n {
        witness.push(Fr::from_le_bytes(data.take(32)?).ok_or("noncanonical witness")?);
    }
    if n == 0 || witness[0] != Fr::ONE {
        return Err("missing constant one");
    }
    Ok(witness)
}
