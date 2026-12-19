// Jacobian coordinates for y² = x³ + b over either coordinate field.
use crate::{fq::Fq, fr::Fr};
use std::ops::{Add, Mul, Neg, Sub};

pub trait Coordinate:
    Copy + Eq + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Neg<Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
    fn square(self) -> Self;
    fn times_difference(self, x: Self, y: Self) -> Self {
        self * (x - y)
    }
    fn inverse(self) -> Option<Self>;
}
impl Coordinate for Fq {
    const ZERO: Self = Fq::ZERO;
    const ONE: Self = Fq::ONE;
    fn square(self) -> Self {
        Fq::square(self)
    }
    #[cfg(feature = "lazy")]
    fn times_difference(self, x: Self, y: Self) -> Self {
        self.mul_diff(x, y)
    }
    fn inverse(self) -> Option<Self> {
        Fq::inverse(self)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Affine<F> {
    pub x: F,
    pub y: F,
}
#[derive(Clone, Copy, Debug)]
pub struct Jacobian<F> {
    pub x: F,
    pub y: F,
    pub z: F,
}
pub type G1Affine = Affine<Fq>;
pub type G1 = Jacobian<Fq>;

impl<F: Coordinate> Affine<F> {
    // snarkjs encodes affine infinity as two zero coordinates.
    pub fn identity() -> Self {
        Self {
            x: F::ZERO,
            y: F::ZERO,
        }
    }
    pub fn is_identity(self) -> bool {
        self.x == F::ZERO && self.y == F::ZERO
    }
    pub fn jacobian(self) -> Jacobian<F> {
        if self.is_identity() {
            Jacobian::identity()
        } else {
            Jacobian {
                x: self.x,
                y: self.y,
                z: F::ONE,
            }
        }
    }
    pub fn scale(self, k: Fr) -> Jacobian<F> {
        let words = k.limbs();
        let mut v = Jacobian::identity();
        for i in (0..254).rev() {
            v = v.double();
            if (words[i / 64] >> (i % 64)) & 1 != 0 {
                v = v.add_mixed(self);
            }
        }
        v
    }
}
impl<F: Coordinate> Jacobian<F> {
    pub fn identity() -> Self {
        Self {
            x: F::ZERO,
            y: F::ONE,
            z: F::ZERO,
        }
    }
    fn normalize(self, iz: F) -> Affine<F> {
        let iz2 = iz.square();
        Affine {
            x: self.x * iz2,
            y: self.y * iz2 * iz,
        }
    }
    pub fn to_affine(self) -> Affine<F> {
        match self.z.inverse() {
            Some(iz) => self.normalize(iz),
            None => Affine::identity(),
        }
    }
    /// The prover needs A and B1 together. Share their inversion.
    pub fn affine_pair(self, b: Self) -> (Affine<F>, Affine<F>) {
        match (self.z * b.z).inverse() {
            Some(inv) => (self.normalize(inv * b.z), b.normalize(inv * self.z)),
            None => (self.to_affine(), b.to_affine()),
        }
    }
    pub fn double(self) -> Self {
        if self.z == F::ZERO || self.y == F::ZERO {
            return Self::identity();
        }
        let xx = self.x.square();
        let yy = self.y.square();
        let yyyy = yy.square();
        let xy = self.x * yy;
        let d = xy + xy;
        let s = d + d;
        let m = xx + xx + xx;
        let x = m.square() - s - s;
        let two = yyyy + yyyy;
        let four = two + two;
        let y = m * (s - x) - four - four;
        let yz = self.y * self.z;
        Self { x, y, z: yz + yz }
    }
    // u1,u2 and s1,s2 are the coordinates with common denominator z.
    #[inline]
    fn combine(self, u1: F, u2: F, s1: F, s2: F, z: F) -> Self {
        let h = u2 - u1;
        let r = s2 - s1;
        if h == F::ZERO {
            return if r == F::ZERO {
                self.double()
            } else {
                Self::identity()
            };
        }
        let hh = h.square();
        let hhh = h * hh;
        let v = u1 * hh;
        let x = r.square() - hhh - v - v;
        let y = r.times_difference(v, x) - s1 * hhh;
        Self { x, y, z: z * h }
    }
    pub fn add_mixed(self, b: Affine<F>) -> Self {
        if b.is_identity() {
            return self;
        }
        if self.z == F::ZERO {
            return b.jacobian();
        }
        #[cfg(feature = "mixed")]
        if self.z == F::ONE {
            let h = b.x - self.x;
            let r = b.y - self.y;
            if h == F::ZERO {
                return if r == F::ZERO {
                    self.double()
                } else {
                    Self::identity()
                };
            }
            let hh = h.square();
            let v = self.x * hh;
            let x = r.square() - v - b.x * hh;
            return Self {
                x,
                y: r.times_difference(v, x) - self.y * (h * hh),
                z: h,
            };
        }
        let zz = self.z.square();
        self.combine(self.x, b.x * zz, self.y, b.y * zz * self.z, self.z)
    }
}
impl<F: Coordinate> Add for Jacobian<F> {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        if self.z == F::ZERO {
            return b;
        }
        if b.z == F::ZERO {
            return self;
        }
        let aa = self.z.square();
        let bb = b.z.square();
        self.combine(
            self.x * bb,
            b.x * aa,
            self.y * bb * b.z,
            b.y * aa * self.z,
            self.z * b.z,
        )
    }
}
