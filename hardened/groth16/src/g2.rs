use crate::{
    fq::Fq,
    g1::{Affine, Coordinate, Jacobian},
};
use std::ops::{Add, Mul, Neg, Sub};

/// c0 + c1 i, with i² = -1, in snarkjs component order.
#[derive(Clone, Copy, Debug, Eq)]
pub struct Fq2(pub Fq, pub Fq);
pub type G2Affine = Affine<Fq2>;
pub type G2 = Jacobian<Fq2>;

impl PartialEq for Fq2 {
    fn eq(&self, b: &Self) -> bool {
        (self.0 == b.0) & (self.1 == b.1)
    }
}
impl Add for Fq2 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
}
impl Sub for Fq2 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
}
impl Neg for Fq2 {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0, -self.1)
    }
}
impl Mul for Fq2 {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let a0 = self.0 * b.0;
        let a1 = self.1 * b.1;
        Self(a0 - a1, self.0.mul_sums(self.1, b.0, b.1) - a0 - a1)
    }
}
impl Coordinate for Fq2 {
    const ZERO: Self = Self(Fq::ZERO, Fq::ZERO);
    const ONE: Self = Self(Fq::ONE, Fq::ZERO);
    fn square(self) -> Self {
        Self(
            self.0.mul_sums(self.1, self.0 - self.1, Fq::ZERO),
            self.0.mul_sums(self.0, self.1, Fq::ZERO),
        )
    }
    fn inverse_or_zero(self) -> Self {
        let d = (self.0.square() + self.1.square()).inverse_or_zero();
        Self(self.0 * d, -self.1 * d)
    }
    fn select(self, b: Self, choice: bool) -> Self {
        Self(self.0.select(b.0, choice), self.1.select(b.1, choice))
    }
}
