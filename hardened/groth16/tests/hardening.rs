#[path = "../../tools/fixture.rs"]
mod fixture;

use wisp_groth16::{
    fq::Fq,
    fr::Fr,
    g1::G1Affine,
    msm::Msm,
    ntt::odd_coset,
    prove::{self, Queries},
    wtns, zkey,
};

#[test]
fn synthetic_witness_and_workers() {
    let (z, w) = fixture::sample();
    let key = zkey::parse(&z).unwrap();
    let witness = wtns::parse(&w).unwrap();
    let r = -Fr::from_u64(97);
    let s = Fr::from_u64(129);
    assert!(prove::prove_with_threads(&key, &witness, r, s, 0).is_err());
    assert!(prove::prove(&key, &[], r, s).is_err());
    let reference = prove::prove(&key, &witness, r, s).unwrap();
    assert_eq!(reference.public_json(), "[\n \"123\"\n]");
    for budget in 1..=8 {
        let p = prove::prove_with_threads(&key, &witness, r, s, budget).unwrap();
        assert_eq!(p.proof_json(), reference.proof_json());
        assert_eq!(p.public_json(), reference.public_json());
    }
    let mut abc = prove::evaluations(&key, &witness).unwrap();
    for v in &mut abc {
        odd_coset(v).unwrap();
    }
    let h = prove::h_scalars(&abc).unwrap();
    let k = prove::scalars(&witness);
    assert!(Queries::new(&key, &[], &h).is_err());
    assert!(Queries::new(&key, &k, &[]).is_err());
    let q = Queries::new(&key, &k, &h).unwrap();
    assert_eq!(q.count(), 320);
    assert!(q.run(usize::MAX).is_none());
    assert!(q.run(q.count()).is_none());
    let mut windows: Vec<_> = (0..q.count()).map(|i| q.run(i).unwrap()).collect();
    let other = q.finish(&key, &witness, r, s, &windows).unwrap();
    assert_eq!(other.proof_json(), reference.proof_json());
    assert!(q.finish(&key, &witness, r, s, &windows[1..]).is_err());
    windows.swap(0, 64);
    assert!(q.finish(&key, &witness, r, s, &windows).is_err());
}
#[test]
fn fixed_window_shape_and_swaps() {
    let g = G1Affine {
        x: Fq::ONE,
        y: Fq::from_u64(2),
    };
    let bases = [g, G1Affine::identity()];
    for k in [Fr::ZERO, Fr::ONE, -Fr::ONE, Fr::from_u64(12345)] {
        let digits = [k.limbs(); 2];
        let msm = Msm::new(&bases, &digits).unwrap();
        assert_eq!(msm.windows(), 64);
        assert!(msm.window_sum(64).is_none());
        assert!(msm.combine(&[]).is_err());
        assert_eq!(msm.evaluate().to_affine(), g.scale(k).to_affine());
        let (mut x, mut y) = (k, Fr::ONE);
        Fr::conditional_swap(&mut x, &mut y, false);
        assert_eq!((x, y), (k, Fr::ONE));
        Fr::conditional_swap(&mut x, &mut y, true);
        assert_eq!((x, y), (Fr::ONE, k));
    }
}

#[test]
fn malformed_and_canonical_are_distinct() {
    let (z, mut w) = fixture::sample();
    for i in 0..z.len() {
        assert!(zkey::parse(&z[..i]).is_err());
    }
    for i in 0..w.len() {
        assert!(wtns::parse(&w[..i]).is_err());
    }
    let n = w.len();
    w[n - 1] ^= 128;
    assert!(wtns::parse(&w).is_err());
    w[n - 1] ^= 128;
    w[n - 32] ^= 1;
    assert_eq!(wtns::parse(&w).unwrap().last(), Some(&Fr::ONE));
}
