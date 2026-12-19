// Fixed blinders for the public synthetic fixture only.
use std::io::{Read, Write};
use wisp_groth16::{fr::Fr, prove, wtns, zkey};

#[inline(never)]
fn entry(io: &mut [u8]) {
    let n = u32::from_le_bytes([io[0], io[1], io[2], io[3]]) as usize;
    let params = zkey::parse(&io[4..4 + n]).unwrap();
    let witness = wtns::parse(&io[4 + n..]).unwrap();
    // Same serial stages as prove_with_threads(..., 1), with no threaded branch.
    let mut abc = prove::evaluations(&params, &witness).unwrap();
    for v in &mut abc {
        wisp_groth16::ntt::odd_coset(v).unwrap();
    }
    let h = prove::h_scalars(&abc).unwrap();
    let k = prove::scalars(&witness);
    let queries = prove::Queries::new(&params, &k, &h).unwrap();
    let mut results = Vec::with_capacity(queries.count());
    for i in 0..queries.count() {
        results.push(queries.run(i));
    }
    let p = queries
        .finish(
            &params,
            &witness,
            Fr::from_u64(123456789),
            -Fr::from_u64(987654321),
            &results,
        )
        .unwrap();
    let values = [
        p.a.x, p.a.y, p.b.x.0, p.b.x.1, p.b.y.0, p.b.y.1, p.c.x, p.c.y,
    ];
    for i in 0..8 {
        io[32 * i..32 * i + 32].copy_from_slice(&values[i].to_le_bytes());
    }
    io[256..288].copy_from_slice(&p.public_signals[0].to_le_bytes());
}

fn main() {
    let mut data = Vec::new();
    std::io::stdin().read_to_end(&mut data).unwrap();
    entry(&mut data);
    std::io::stdout().write_all(&data[..288]).unwrap();
}
