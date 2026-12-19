use wisp_groth16::{fq::Fq, fr::Fr, g1::G1Affine, glv, msm};
#[test]
fn decomposition() {
    let g = G1Affine {
        x: Fq::ONE,
        y: Fq::from_u64(2),
    };
    let mut k = Fr::from_u64(91);
    let mut scalars = vec![Fr::ZERO, Fr::ONE, -Fr::ONE, -Fr::from_u64(2)];
    let mut bit = Fr::ONE;
    for _ in 0..254 {
        scalars.push(bit);
        scalars.push(bit - Fr::ONE);
        scalars.push(-bit);
        bit = bit + bit;
    }
    let mut state = 0xab891ced162a73f4u64;
    for _ in 0..4096 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        k = k.square() + Fr::from_u64(state);
        scalars.push(k)
    }
    let mut points = Vec::new();
    let mut words = Vec::new();
    let mut p = g.jacobian();
    for (i, k) in scalars.iter().enumerate() {
        if i < 832 {
            let a = glv::msm(&[g], &[k.limbs()]).unwrap().to_affine();
            assert_eq!(a, g.scale(*k).to_affine());
        }
        points.push(p.to_affine());
        words.push(k.limbs());
        p = p.add_mixed(g);
    }
    assert_eq!(
        glv::msm(&points, &words).unwrap().to_affine(),
        msm::msm(&points, &words).unwrap().to_affine()
    );
    assert!(glv::msm(&[g], &[Fr::MODULUS]).is_none());
}
