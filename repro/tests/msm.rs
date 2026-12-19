mod support;
use support::{Read, point};
use wisp_groth16::{
    fq::Fq,
    fr::Fr,
    g1::{Affine, Jacobian},
    g2::Fq2,
    msm::msm,
};

fn check<F: Read>(name: &str) {
    let data = std::fs::read(format!("tests/vectors/{name}")).unwrap();
    let mut b = &data[..];
    let g = point::<F>(&mut b);
    let mut p = g.jacobian();
    assert!(msm::<F>(&[], &[]).unwrap().to_affine().is_identity());
    assert_eq!(
        msm(&[g, g], &[[0; 4], [1, 0, 0, 0]]).unwrap().to_affine(),
        g
    );
    // Test the carry beyond the high limb using 2^256 - 1.
    let mut expected = Fr::ONE;
    for _ in 0..256 {
        expected = expected + expected;
    }
    assert_eq!(
        msm(&[g], &[[u64::MAX; 4]]).unwrap().to_affine(),
        g.scale(expected - Fr::ONE).to_affine()
    );
    let mut k = Fr::from_u64(42);
    let mut bases = vec![];
    let mut scalars = vec![];
    for _ in 0..4096 {
        bases.push(p.to_affine());
        scalars.push(k.limbs());
        p = p.add_mixed(g);
        k = k.square() + Fr::from_u64(17);
    }
    assert_eq!(msm(&bases, &scalars).unwrap().to_affine(), point(&mut b));
    assert!(msm(&bases, &scalars[..10]).is_none());
    let mut naive = Jacobian::identity();
    for i in 0..64 {
        if i % 11 == 0 {
            bases[i] = Affine::identity();
        }
        k = k.square() + Fr::from_u64(51);
        let k = match i % 7 {
            0 => Fr::ZERO,
            1 => Fr::ONE,
            2 => -Fr::ONE,
            _ => k,
        };
        scalars[i] = k.limbs();
        bases[i] = bases[i].scale(k + Fr::from_u64(3)).to_affine();
        naive = naive + bases[i].scale(k);
    }
    assert_eq!(
        msm(&bases[..64], &scalars[..64]).unwrap().to_affine(),
        naive.to_affine()
    );
}
#[test]
fn pippenger() {
    check::<Fq>("msm1");
    check::<Fq2>("msm2");
}

#[test]
fn batch_exceptions() {
    let data = std::fs::read("tests/vectors/msm1").unwrap();
    let g = point::<Fq>(&mut &data[..]);
    let mut bases = vec![g; 4096];
    let mut scalars = Vec::new();
    let mut total = Fr::ZERO;
    for i in 0..4096 {
        let k = Fr::from_u64(2 + i % 480);
        scalars.push(k.limbs());
        if (i / 480) % 3 == 0 {
            bases[i as usize].y = -g.y;
            total = total - k;
        } else {
            total = total + k;
        }
    }
    assert_eq!(
        msm(&bases, &scalars).unwrap().to_affine(),
        g.scale(total).to_affine()
    );
}
