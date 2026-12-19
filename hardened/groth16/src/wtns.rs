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
    let mut valid = true;
    for _ in 0..n {
        let (value, ok) = Fr::decode_checked(data.take(32)?).ok_or("word width")?;
        witness.push(value);
        valid &= ok;
    }
    valid &= witness.first() == Some(&Fr::ONE);
    if !valid {
        witness.fill(Fr::ZERO);
        std::hint::black_box(&witness);
        return Err("invalid witness");
    }
    Ok(witness)
}
