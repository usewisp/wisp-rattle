use wisp_groth16::{
    fq::Fq,
    g1::{Affine, Coordinate},
    g2::Fq2,
};
pub trait Read: Coordinate + std::fmt::Debug {
    fn read(b: &mut &[u8]) -> Self;
}
impl Read for Fq {
    fn read(b: &mut &[u8]) -> Self {
        let x = Fq::from_montgomery(&b[..32]).unwrap();
        *b = &b[32..];
        x
    }
}
impl Read for Fq2 {
    fn read(b: &mut &[u8]) -> Self {
        Fq2(Fq::read(b), Fq::read(b))
    }
}
pub fn point<F: Read>(b: &mut &[u8]) -> Affine<F> {
    Affine {
        x: F::read(b),
        y: F::read(b),
    }
}
