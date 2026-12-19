mod support;
use support::{Read, point};
use wisp_groth16::{fq::Fq, fr::Fr, g1::Affine, g2::Fq2};
fn check<F: Read>(name: &str) {
    let data = std::fs::read(format!("tests/vectors/{name}")).unwrap();
    let mut b = &data[..];
    for _ in 0..8 {
        let k = Fr::from_le_bytes(&b[..32]).unwrap();
        b = &b[32..];
        let a = point::<F>(&mut b);
        let q = point::<F>(&mut b);
        let p = a.jacobian();
        let two = point(&mut b);
        let sum = point(&mut b);
        assert_eq!(p.double().to_affine(), two);
        assert_eq!(p.add_mixed(a).to_affine(), two);
        assert_eq!((p + p).to_affine(), two);
        assert_eq!(p.add_mixed(q).to_affine(), sum);
        assert_eq!((p + q.jacobian()).to_affine(), sum);
        assert_eq!(a.scale(k).to_affine(), point(&mut b));
        assert_eq!(
            (p.double() + q.jacobian().double()).to_affine(),
            point(&mut b)
        );
        let infinity = Affine::identity().jacobian();
        assert_eq!(p.double().affine_pair(q.jacobian()), (two, q));
        assert_eq!(infinity.affine_pair(p), (Affine::identity(), a));
        assert_eq!(p.affine_pair(infinity), (a, Affine::identity()));
        let neg = Affine { x: a.x, y: -a.y };
        assert!(p.add_mixed(neg).to_affine().is_identity());
        assert!((p + neg.jacobian()).to_affine().is_identity());
        assert_eq!(a.scale(Fr::ZERO).to_affine(), Affine::identity());
        assert_eq!(p.add_mixed(Affine::identity()).to_affine(), a);
    }
    assert!(b.is_empty());
}
#[test]
fn groups() {
    check::<Fq>("g1");
    check::<Fq2>("g2");
}
