// In-memory format fixture only. No setup, constraint satisfaction or proof validity implied.
use wisp_groth16::{fq::Fq, fr::Fr};
fn words(b: &mut Vec<u8>, xs: &[u32]) {
    for x in xs {
        b.extend(x.to_le_bytes())
    }
}
fn modulus(b: &mut Vec<u8>, p: [u64; 4]) {
    words(b, &[32]);
    for x in p {
        b.extend(x.to_le_bytes())
    }
}
fn file(magic: &[u8], parts: &[Vec<u8>]) -> Vec<u8> {
    let mut out = magic.to_vec();
    words(
        &mut out,
        &[if magic == b"wtns" { 2 } else { 1 }, parts.len() as u32],
    );
    for (i, p) in parts.iter().enumerate() {
        words(&mut out, &[i as u32 + 1, p.len() as u32, 0]);
        out.extend(p)
    }
    out
}
pub fn sample() -> (Vec<u8>, Vec<u8>) {
    let g = include_bytes!("../groth16/tests/vectors/msm1")[..64].to_vec();
    let q = include_bytes!("../groth16/tests/vectors/msm2")[..128].to_vec();
    let mut header = vec![];
    modulus(&mut header, Fq::MODULUS);
    modulus(&mut header, Fr::MODULUS);
    words(&mut header, &[8, 1, 8]);
    for a in [&g, &g, &q, &q, &g, &q] {
        header.extend(a)
    }
    let mut terms = vec![];
    words(&mut terms, &[16]);
    for i in 0..8 {
        for j in 0..2 {
            words(&mut terms, &[j, i, (i + j) % 8]);
            terms.extend(Fr::from_u64((i + 2 * j + 1) as u64).to_montgomery())
        }
    }
    let z = file(
        b"zkey",
        &[
            1u32.to_le_bytes().to_vec(),
            header,
            g.repeat(2),
            terms,
            g.repeat(8),
            g.repeat(8),
            q.repeat(8),
            g.repeat(6),
            g.repeat(8),
        ],
    );
    let mut h = vec![];
    modulus(&mut h, Fr::MODULUS);
    words(&mut h, &[8]);
    let mut v = vec![];
    for x in [
        Fr::ONE,
        Fr::from_u64(123),
        Fr::ZERO,
        -Fr::ONE,
        Fr::ONE,
        Fr::from_u64(44),
        -Fr::from_u64(97),
        Fr::ZERO,
    ] {
        v.extend(x.to_le_bytes())
    }
    (z, file(b"wtns", &[h, v]))
}
