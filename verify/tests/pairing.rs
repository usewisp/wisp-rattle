use wisp_verify::{
    fq::Fq,
    fr::Fr,
    g1::G1Affine,
    g2::{Fq2, G2Affine},
    pairing::pairing,
    tower::{Fq6, Fq12},
};
fn fq(s: &str) -> Fq {
    let mut a = Fq::ZERO;
    for c in s.bytes() {
        a = a * Fq::from_u64(10) + Fq::from_u64((c - b'0') as u64);
    }
    a
}
fn pow(x: Fq12, words: &[u64]) -> Fq12 {
    let mut r = Fq12::ONE;
    for &w in words.iter().rev() {
        for i in (0..64).rev() {
            r = r.square();
            if w >> i & 1 != 0 {
                r = r * x;
            }
        }
    }
    r
}
#[test]
fn bilinear() {
    let (p, q) = generators();
    let e = pairing(p, q).unwrap();
    assert_ne!(e, Fq12::ONE);
    assert_eq!(pow(e, &Fr::MODULUS), Fq12::ONE);
    for (i, j) in [(1, 2), (3, 1), (7, 11), (12345, 67891)] {
        assert_eq!(
            pairing(
                p.scale(Fr::from_u64(i)).to_affine(),
                q.scale(Fr::from_u64(j)).to_affine()
            )
            .unwrap(),
            pow(e, &[i * j])
        );
    }
}
#[test]
fn tower() {
    let z = |a, b| Fq2(Fq::from_u64(a), Fq::from_u64(b));
    let x = Fq12(
        Fq6(z(1, 2), z(3, 4), z(5, 6)),
        Fq6(z(7, 8), z(9, 10), z(11, 12)),
    );
    assert_eq!(x.square(), x * x);
    assert_eq!(x * x.inverse().unwrap(), Fq12::ONE);
    assert_eq!(x.frobenius(), pow(x, &Fq::MODULUS));
    assert_eq!(
        x.final_exponentiation().unwrap(),
        pow(x, &include!("data/exponent.rs"))
    );
    assert!(Fq12(Fq6::ZERO, Fq6::ZERO).final_exponentiation().is_none());
}

fn generators() -> (G1Affine, G2Affine) {
    let p = G1Affine {
        x: Fq::ONE,
        y: Fq::from_u64(2),
    };
    let q = G2Affine {
        x: Fq2(
            fq("10857046999023057135944570762232829481370756359578518086990519993285655852781"),
            fq("11559732032986387107991004021392285783925812861821192530917403151452391805634"),
        ),
        y: Fq2(
            fq("8495653923123431417604973247489272438418190587263600148770280649306958101930"),
            fq("4082367875863433681332203403145435568316851327593401208105741076214120093531"),
        ),
    };
    (p, q)
}
use wisp_verify::{BatchItem, VerificationKey, g1::Coordinate, verify, verify_batch};
fn g1(p: G1Affine) -> Vec<u8> {
    [p.x.to_le_bytes(), p.y.to_le_bytes()].concat()
}
fn g2(p: G2Affine) -> Vec<u8> {
    [
        p.x.0.to_le_bytes(),
        p.x.1.to_le_bytes(),
        p.y.0.to_le_bytes(),
        p.y.1.to_le_bytes(),
    ]
    .concat()
}
fn limbs(words: [u64; 4]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

// Algebraic test data only. With every key point a generator,
// A=(3+signal)P, B=Q, C=P satisfy the pairing equation.
fn example(s: Fr) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let (p, q) = generators();
    let key = [
        1u32.to_le_bytes().to_vec(),
        g1(p),
        g2(q),
        g2(q),
        g2(q),
        g1(p),
        g1(p),
    ]
    .concat();
    let proof = [g1(p.scale(s + Fr::from_u64(3)).to_affine()), g2(q), g1(p)].concat();
    (key, s.to_le_bytes().to_vec(), proof)
}
#[test]
fn malformed() {
    let (key, s, p) = example(Fr::ZERO);
    let vk = VerificationKey::parse(&key).unwrap();
    assert!(verify(&vk, &s, &p));
    for i in 0..key.len() {
        assert!(VerificationKey::parse(&key[..i]).is_none());
    }
    for i in 0..p.len() {
        assert!(!verify(&vk, &s, &p[..i]));
    }
    for i in 0..s.len() {
        assert!(!verify(&vk, &s[..i], &p));
    }
    assert!(!verify(&vk, &s, &[p.clone(), vec![0]].concat()));
    assert!(!verify(&vk, &[0; 64], &p));
    assert!(VerificationKey::parse(&[key.clone(), vec![0]].concat()).is_none());
    let mut bad = key.clone();
    bad[..4].fill(255);
    assert!(VerificationKey::parse(&bad).is_none());
    for i in (4..key.len()).step_by(32) {
        let mut bad = key.clone();
        bad[i..i + 32].copy_from_slice(&limbs(Fq::MODULUS));
        assert!(VerificationKey::parse(&bad).is_none());
        bad[i..i + 32].fill(0);
        assert!(VerificationKey::parse(&bad).is_none());
    }
    for i in (0..256).step_by(32) {
        let mut bad = p.clone();
        bad[i..i + 32].copy_from_slice(&limbs(Fq::MODULUS));
        assert!(!verify(&vk, &s, &bad));
    }
    for (a, b) in [(0, 64), (64, 192), (192, 256)] {
        let mut bad = p.clone();
        bad[a..b].fill(0);
        assert!(!verify(&vk, &s, &bad));
    }
    assert!(!verify(&vk, &limbs(Fr::MODULUS), &p));
    assert!(!verify(&vk, &[255; 32], &p));
    assert!(Fq::from_le_bytes(&limbs(Fq::MODULUS)).is_none());
    assert!(Fr::from_le_bytes(&limbs(Fr::MODULUS)).is_none());
}
#[test]
fn twist_subgroup() {
    let (x, y, z) = include!("data/twist.rs");
    let point = G2Affine {
        x: Fq2(fq(x), Fq::ZERO),
        y: Fq2(fq(y), fq(z)),
    };
    assert_eq!(
        (point.y.square() - point.x.square() * point.x) * Fq2(Fq::from_u64(9), Fq::ONE),
        Fq2(Fq::from_u64(3), Fq::ZERO)
    );
    // [r]T = [r-1]T + T, with r-1 in Fr.
    assert_ne!(point.scale(-Fr::ONE).add_mixed(point).z, Fq2::ZERO);
    let (key, s, mut p) = example(Fr::ONE);
    let vk = VerificationKey::parse(&key).unwrap();
    p[64..192].copy_from_slice(&g2(point));
    assert!(!verify(&vk, &s, &p));
    for i in [68, 196, 324] {
        let mut bad = key.clone();
        bad[i..i + 128].copy_from_slice(&g2(point));
        assert!(VerificationKey::parse(&bad).is_none());
    }
}
#[test]
fn batch_and_zero_public_point() {
    let (key, s, p) = example(-Fr::ONE);
    let vk = VerificationKey::parse(&key).unwrap();
    assert!(verify(&vk, &s, &p));
    let (_, s2, p2) = example(Fr::ONE);
    let a = BatchItem {
        signals: &s,
        proof: &p,
        weight: 7,
    };
    let b = BatchItem {
        signals: &s2,
        proof: &p2,
        weight: u128::MAX,
    };
    assert!(verify_batch(&vk, &[a, b]));
    assert!(!verify_batch(&vk, &[]));
    assert!(!verify_batch(
        &vk,
        &[BatchItem {
            signals: &s,
            proof: &p,
            weight: 0
        }]
    ));
    let wrong = [
        BatchItem {
            signals: &s,
            proof: &p2,
            weight: 9,
        },
        BatchItem {
            signals: &s2,
            proof: &p,
            weight: 10,
        },
    ];
    assert!(!verify_batch(&vk, &wrong));
}
