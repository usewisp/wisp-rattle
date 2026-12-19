// Jacobian coordinates for y² = x³ + b over either coordinate field.
use crate::{fq::Fq, fr::Fr};
use std::ops::{Add, Mul, Neg, Sub};

pub trait Coordinate:
    Copy + Eq + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Neg<Output = Self>
{
    const ZERO: Self;
    const ONE: Self;
    fn square(self) -> Self;
    fn inverse_or_zero(self) -> Self;
    fn select(self, other: Self, choice: bool) -> Self;
    fn inverse(self) -> Option<Self> {
        let value = self.inverse_or_zero();
        (value != Self::ZERO).then_some(value)
    }
}
impl Coordinate for Fq {
    const ZERO: Self = Fq::ZERO;
    const ONE: Self = Fq::ONE;
    fn square(self) -> Self {
        Fq::square(self)
    }
    fn inverse_or_zero(self) -> Self {
        Fq::inverse_or_zero(self)
    }
    fn select(self, other: Self, choice: bool) -> Self {
        Fq::select(self, other, choice)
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
        (self.x == F::ZERO) & (self.y == F::ZERO)
    }
    pub fn jacobian(self) -> Jacobian<F> {
        Jacobian {
            x: self.x,
            y: self.y,
            z: F::ONE,
        }
        .select(Jacobian::identity(), self.is_identity())
    }
    pub fn scale(self, k: Fr) -> Jacobian<F> {
        let words = k.limbs();
        let table = self.multiples();
        let mut v = Jacobian::identity();
        for i in (0..64).rev() {
            for _ in 0..4 {
                v = v.double();
            }
            v = v + Jacobian::lookup(&table, words, i);
        }
        v
    }
    pub(crate) fn multiples(self) -> [Jacobian<F>; 16] {
        let mut table = [Jacobian::identity(); 16];
        table[1] = self.jacobian();
        for i in 1..8 {
            table[2 * i] = table[i].double();
            table[2 * i + 1] = table[2 * i].add_mixed(self);
        }
        table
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
    #[inline]
    fn select(self, other: Self, choice: bool) -> Self {
        Self {
            x: self.x.select(other.x, choice),
            y: self.y.select(other.y, choice),
            z: self.z.select(other.z, choice),
        }
    }
    // Four-bit windows, always in 0..64. Digit zero selects infinity.
    pub(crate) fn lookup(table: &[Self; 16], words: [u64; 4], window: usize) -> Self {
        let d = (words[window / 16] >> (4 * (window % 16))) & 15;
        let mut p = table[0];
        for i in 1..16 {
            p = p.select(table[i], d == i as u64);
        }
        p
    }
    fn normalize(self, iz: F) -> Affine<F> {
        let iz2 = iz.square();
        Affine {
            x: self.x * iz2,
            y: self.y * iz2 * iz,
        }
    }
    pub fn to_affine(self) -> Affine<F> {
        self.normalize(self.z.inverse_or_zero())
    }
    pub fn affine_pair(self, b: Self) -> (Affine<F>, Affine<F>) {
        (self.to_affine(), b.to_affine())
    }
    pub fn double(self) -> Self {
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
            .select(Self::identity(), (self.z == F::ZERO) | (self.y == F::ZERO))
    }
    // u1,u2 and s1,s2 are the coordinates with common denominator z.
    #[inline]
    fn combine(self, u1: F, u2: F, s1: F, s2: F, z: F) -> Self {
        let h = u2 - u1;
        let r = s2 - s1;
        let hh = h.square();
        let hhh = h * hh;
        let v = u1 * hh;
        let x = r.square() - hhh - v - v;
        let y = r * (v - x) - s1 * hhh;
        let special = Self::identity().select(self.double(), r == F::ZERO);
        Self { x, y, z: z * h }.select(special, h == F::ZERO)
    }
    pub fn add_mixed(self, b: Affine<F>) -> Self {
        let zz = self.z.square();
        self.combine(self.x, b.x * zz, self.y, b.y * zz * self.z, self.z)
            .select(b.jacobian(), self.z == F::ZERO)
            .select(self, b.is_identity())
    }
}
impl<F: Coordinate> Add for Jacobian<F> {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        let aa = self.z.square();
        let bb = b.z.square();
        self.combine(
            self.x * bb,
            b.x * aa,
            self.y * bb * b.z,
            b.y * aa * self.z,
            self.z * b.z,
        )
        .select(b, self.z == F::ZERO)
        .select(self, b.z == F::ZERO)
    }
}
