use wisp_poseidon::{
    Fr,
    note::{DEPTH, MerklePath},
};

#[test]
fn fixed_width_and_swap() {
    for x in [Fr::ZERO, Fr::ONE, -Fr::ONE, Fr::from_u64(u64::MAX)] {
        let bytes = x.decimal_fixed();
        assert!(bytes.iter().all(u8::is_ascii_digit));
        let padded = std::str::from_utf8(&bytes).unwrap();
        assert_eq!(padded, format!("{:0>77}", x.to_decimal()));
        assert_eq!(Fr::from_decimal(padded), Some(x));
        let (mut a, mut b) = (x, Fr::ZERO);
        Fr::conditional_swap(&mut a, &mut b, false);
        assert_eq!((a, b), (x, Fr::ZERO));
        Fr::conditional_swap(&mut a, &mut b, true);
        assert_eq!((a, b), (Fr::ZERO, x));
    }
    assert_eq!(Fr::ZERO.inverse_or_zero(), Fr::ZERO);
}
#[test]
fn path_validity() {
    let mut path = MerklePath {
        elements: [Fr::ONE; DEPTH],
        indices: [0; DEPTH],
    };
    let root = path.root(Fr::ZERO).unwrap();
    for i in 0..DEPTH {
        path.indices[i] = 2;
        assert_eq!(path.root(Fr::ZERO), None);
        path.indices[i] = 1;
        assert!(!path.verify(Fr::ZERO, root));
        path.indices[i] = 0;
    }
}
