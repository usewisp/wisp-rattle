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
