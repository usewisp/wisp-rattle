mod fixture;
use std::{hint::black_box as bb, time::Instant};
use wisp_groth16::{fq::Fq, fr::Fr, g1::G1Affine, msm::msm, prove::prove, wtns, zkey};
use wisp_poseidon::{Fr as P, poseidon::hash2};
use wisp_scan::{Scanner, aes::Aes, digest::Hmac};
fn cost<T>(n: u32, mut f: impl FnMut() -> T) -> u128 {
    bb(f());
    let mut runs = [0; 7];
    for r in &mut runs {
        let t = Instant::now();
        for _ in 0..n {
            bb(f());
        }
        *r = t.elapsed().as_nanos() / n as u128
    }
    runs.sort();
    runs[3]
}
fn main() {
    let (z, w) = fixture::sample();
    let key = zkey::parse(&z).unwrap();
    let witness = wtns::parse(&w).unwrap();
    let a = -Fr::from_u64(97);
    let b = Fr::from_u64(129);
    let make = || prove(bb(&key), bb(&witness), bb(a), bb(b)).unwrap();
    let p = make();
    if std::env::args().nth(1).is_some() {
        use std::io::Write;
        for bytes in [
            z,
            w,
            a.to_le_bytes().to_vec(),
            b.to_le_bytes().to_vec(),
            p.proof_json().into_bytes(),
            p.public_json().into_bytes(),
        ] {
            let mut out = std::io::stdout().lock();
            out.write_all(&(bytes.len() as u32).to_le_bytes()).unwrap();
            out.write_all(&bytes).unwrap()
        }
        return;
    }
    let g = G1Affine {
        x: Fq::ONE,
        y: Fq::from_u64(2),
    };
    let bases = [g; 128];
    let mut k = [[0; 4]; 128];
    let mut x = a;
    for i in 0..128 {
        x = x.square() + b;
        k[i] = match i % 4 {
            0 => Fr::ZERO,
            1 => Fr::ONE,
            _ => x,
        }
        .limbs()
    }
    let aes = Aes::new(&[5; 32]).unwrap();
    let scanner = Scanner::new(&[5; 64]);
    let mut rec = [7; 116];
    rec[..8].copy_from_slice(&2u64.to_be_bytes());
    let mut legacy = vec![11u8; 16];
    let mut body = b"1001|42|7|11111111111111111111111111111112".to_vec();
    Aes::new(&[5; 16]).unwrap().ctr([11; 16], &mut body);
    let tag = Hmac::new(&[5; 15]).tag_iv([11; 16], &body);
    legacy.extend(&tag[..16]);
    legacy.extend(&body);
    assert_eq!(scanner.trial(0, &legacy).unwrap().unwrap().amount, 1001);
    let y = -P::from_u64(41);
    let path = wisp_poseidon::note::MerklePath {
        elements: [y; 26],
        indices: [1; 26],
    };
    let input = y.to_decimal();

    let rows = [
        (
            "fr_mul_100",
            cost(3000, || {
                let mut x = bb(a);
                for _ in 0..100 {
                    x = x * bb(b)
                }
                x
            }),
        ),
        ("fr_inv", cost(500, || bb(a).inverse())),
        ("g1_scale", cost(25, || bb(g).scale(bb(a)))),
        ("msm128", cost(3, || msm(bb(&bases), bb(&k)))),
        ("parse_w", cost(5000, || wtns::parse(bb(&w)))),
        ("parse_z", cost(5000, || zkey::parse(bb(&z)).unwrap())),
        ("proof8", cost(3, make)),
        ("hash2", cost(400, || hash2(bb(y), bb(y)))),
        ("merkle_root", cost(30, || path.root(bb(y)))),
        ("parse_decimal", cost(20000, || P::from_decimal(bb(&input)))),
        ("decimal", cost(20000, || bb(y).to_decimal())),
        ("aes256", cost(10000, || aes.block(bb([3; 16])))),
        ("legacy_owned", cost(2000, || scanner.trial(1, bb(&legacy)))),
        ("trial", cost(2000, || scanner.trial(1, bb(&rec)))),
        (
            "scanner_init_drop",
            cost(200, || Scanner::new(bb(&[5; 64]))),
        ),
    ];
    print!("{{");
    for (i, (name, t)) in rows.iter().enumerate() {
        if i > 0 {
            print!(",")
        }
        print!("\"{name}\":{t}")
    }
    println!("}}");
}
