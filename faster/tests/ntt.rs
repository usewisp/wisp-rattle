use wisp_groth16::{
    fr::Fr,
    ntt::{fft, odd_coset},
};
#[test]
fn reference_domain() {
    let v = std::fs::read("tests/vectors/ntt").unwrap();
    assert_eq!(v.len(), 24 * 32);
    let mut rows = v.as_chunks::<32>().0.iter();
    let orig: Vec<_> = (0..65536u64).map(|i| Fr::from_u64(i * i + 17)).collect();
    for kind in 0..3 {
        let mut a = orig.clone();
        if kind == 2 {
            odd_coset(&mut a).unwrap();
        } else {
            fft(&mut a, kind == 1).unwrap();
        }
        for i in [0, 1, 2, 3, 42, 12345, 32768, 65535] {
            assert_eq!(
                a[i].to_montgomery(),
                *rows.next().unwrap(),
                "kind={kind} i={i}"
            );
        }
        if kind == 0 {
            fft(&mut a, true).unwrap();
            assert_eq!(a, orig);
        }
    }
    assert!(fft(&mut [], false).is_err());
    assert!(odd_coset(&mut [Fr::ONE; 3]).is_err());
}

#[test]
fn fused_coset() {
    use wisp_groth16::ntt::CosetPlan;
    for log in 0..=16 {
        let n = 1usize << log;
        let plan = CosetPlan::new(n).unwrap();
        let mut x = Fr::ONE;
        let mut v = vec![Fr::ZERO; n];
        for (i, item) in v.iter_mut().enumerate() {
            x = x.square() + Fr::from_u64(17);
            if i % 5 != 1 && (log % 2 == 0 || i <= n / 2) {
                *item = x
            }
        }
        let mut expected = v.clone();
        odd_coset(&mut expected).unwrap();
        plan.transform(&mut v).unwrap();
        assert_eq!(v, expected);
        assert!(plan.transform(&mut []).is_err());
    }
}

#[cfg(feature = "split")]
#[test]
fn two_halves() {
    use wisp_groth16::ntt::CosetPlan;
    for log in 1..=16 {
        let n = 1usize << log;
        let mut v: Vec<_> = (0..n).map(|i| Fr::from_u64(i as u64)).collect();
        let mut expected = v.clone();
        odd_coset(&mut expected).unwrap();
        let plan = CosetPlan::new(n).unwrap();
        plan.open(&mut v).unwrap();
        let half = CosetPlan::new(n / 2).unwrap();
        for part in v.chunks_exact_mut(n / 2) {
            half.transform(part).unwrap()
        }
        plan.close(&mut v).unwrap();
        assert_eq!(v, expected);
    }
}
