use wisp_groth16::{fq::Fq, fr::Fr};
macro_rules! check {
    ($test:ident,$f:ident) => {
        #[test]
        fn $test() {
            let data = std::fs::read(concat!("tests/vectors/", stringify!($test))).unwrap();
            assert_eq!(data.len(), 32 * 320);
            for row in data.chunks_exact(320) {
                let x = $f::from_le_bytes(&row[..32]).unwrap();
                let y = $f::from_le_bytes(&row[32..64]).unwrap();
                assert_eq!(x.to_le_bytes(), &row[..32]);
                assert_eq!(x.to_montgomery(), &row[64..96]);
                assert_eq!(Some(x), $f::from_montgomery(&row[64..96]));
                for (v, b) in [
                    x + y,
                    x - y,
                    -x,
                    x * y,
                    x.square(),
                    x.inverse().unwrap_or($f::ZERO),
                    x.pow(y.limbs()),
                ]
                .into_iter()
                .zip(row[96..].chunks_exact(32))
                {
                    assert_eq!(v.to_le_bytes(), b);
                }
            }
            let p: Vec<_> = $f::MODULUS.into_iter().flat_map(u64::to_le_bytes).collect();
            assert_eq!($f::from_le_bytes(&p), None);
            assert_eq!($f::from_montgomery(&p), None);
            assert_eq!($f::ZERO.inverse(), None);
            assert_eq!($f::from_u64(1), $f::ONE);
        }
    };
}
check!(fq, Fq);
check!(fr, Fr);

#[test]
fn squaring_matches_product() {
    let mut x = -Fq::ONE;
    let mut y = -Fr::ONE;
    for _ in 0..10000 {
        assert_eq!(x.square(), x * x);
        assert_eq!(y.square(), y * y);
        x = x.square() + Fq::from_u64(31);
        y = y.square() + Fr::from_u64(37);
    }
}
