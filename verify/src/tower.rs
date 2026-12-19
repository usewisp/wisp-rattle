// v³ = 9 + i, w² = v. Coefficients in ascending degree.
use crate::constants::{FROB1, FROB2, FROB3, FROB4, FROB5, U};
use crate::{fq::Fq, g1::Coordinate, g2::Fq2};
use std::ops::{Add, Mul, Neg, Sub};

impl Fq2 {
    pub(crate) fn conj(self) -> Self {
        Self(self.0, -self.1)
    }
    pub(crate) fn scale(self, x: Fq) -> Self {
        Self(self.0 * x, self.1 * x)
    }
    fn xi(self) -> Self {
        let two = self + self;
        let four = two + two;
        let nine = four + four + self;
        Self(nine.0 - self.1, nine.1 + self.0)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fq6(pub Fq2, pub Fq2, pub Fq2);
impl Fq6 {
    pub const ZERO: Self = Self(Fq2::ZERO, Fq2::ZERO, Fq2::ZERO);
    pub const ONE: Self = Self(Fq2::ONE, Fq2::ZERO, Fq2::ZERO);
    fn v(self) -> Self {
        Self(self.2.xi(), self.0, self.1)
    }
    fn scale(self, b: Fq2) -> Self {
        Self(self.0 * b, self.1 * b, self.2 * b)
    }
    fn sparse(self, x: Fq2, y: Fq2) -> Self {
        let a = self.0 * x;
        let b = self.1 * y;
        Self(
            a + (self.2 * y).xi(),
            (self.0 + self.1) * (x + y) - a - b,
            self.2 * x + b,
        )
    }
    pub fn square(self) -> Self {
        let a = self.0.square();
        let b = self.0 * self.1;
        let c = (self.0 - self.1 + self.2).square();
        let d = self.1 * self.2;
        let e = self.2.square();
        Self(a + (d + d).xi(), b + b + e.xi(), c - a - e + b + b + d + d)
    }
    pub fn inverse(self) -> Option<Self> {
        let a = self.0.square() - (self.1 * self.2).xi();
        let b = self.2.square().xi() - self.0 * self.1;
        let c = self.1.square() - self.0 * self.2;
        let d = (self.0 * a + (self.1 * c + self.2 * b).xi()).inverse()?;
        Some(Self(a, b, c).scale(d))
    }
}
impl Add for Fq6 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for Fq6 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Neg for Fq6 {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0, -self.1, -self.2)
    }
}
impl Mul for Fq6 {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let x = self.0 * b.0;
        let y = self.1 * b.1;
        let z = self.2 * b.2;
        Self(
            x + ((self.1 + self.2) * (b.1 + b.2) - y - z).xi(),
            (self.0 + self.1) * (b.0 + b.1) - x - y + z.xi(),
            (self.0 + self.2) * (b.0 + b.2) - x - z + y,
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Fq12(pub Fq6, pub Fq6);
impl Mul for Fq12 {
    type Output = Self;
    fn mul(self, b: Self) -> Self {
        let x = self.0 * b.0;
        let y = self.1 * b.1;
        Self(x + y.v(), (self.0 + self.1) * (b.0 + b.1) - x - y)
    }
}
impl Fq12 {
    pub const ONE: Self = Self(Fq6::ONE, Fq6::ZERO);
    pub fn inverse(self) -> Option<Self> {
        let d = (self.0.square() - self.1.square().v()).inverse()?;
        Some(Self(self.0 * d, -self.1 * d))
    }
    pub fn square(self) -> Self {
        let t = self.0 * self.1;
        Self((self.0 + self.1) * (self.0 + self.1.v()) - t - t.v(), t + t)
    }
    pub(crate) fn line(self, a: Fq2, b: Fq2, c: Fq2) -> Self {
        // Multiply by a + bw + cw³.
        let x = self.0.scale(a);
        let y = self.1.sparse(b, c);
        Self(x + y.v(), (self.0 + self.1).sparse(a + b, c) - x - y)
    }
    fn conj(self) -> Self {
        Self(self.0, -self.1)
    }
    pub fn frobenius(self) -> Self {
        let Self(Fq6(a, b, c), Fq6(d, e, f)) = self;
        Self(
            Fq6(a.conj(), b.conj() * FROB2, c.conj() * FROB4),
            Fq6(d.conj() * FROB1, e.conj() * FROB3, f.conj() * FROB5),
        )
    }
    // Granger-Scott squaring, only after the easy exponent.
    fn cyclo_square(self) -> Self {
        fn pair(a: Fq2, b: Fq2) -> (Fq2, Fq2) {
            let ab = a * b;
            ((a + b) * (a + b.xi()) - ab - ab.xi(), ab + ab)
        }
        fn update(x: Fq2, y: Fq2) -> Fq2 {
            let t = x - y;
            t + t + x
        }
        let Self(Fq6(a, b, c), Fq6(d, e, f)) = self;
        let (p, q) = pair(a, e);
        let (r, s) = pair(d, c);
        let (t, u) = pair(b, f);
        Self(
            Fq6(update(p, a), update(r, b), update(t, c)),
            Fq6(update(u.xi(), -d), update(q, -e), update(s, -f)),
        )
    }
    fn pow_u(self) -> Self {
        let mut r = self;
        for i in (0..62).rev() {
            r = r.cyclo_square();
            if (U >> i) & 1 != 0 {
                r = r * self;
            }
        }
        r
    }
    pub fn final_exponentiation(self) -> Option<Self> {
        // Easy part (q^6-1)(q²+1), then conjugation gives inversion.
        let a = self.conj() * self.inverse()?;
        let x = a.frobenius().frobenius() * a;
        // Hard exponent (q^4-q²+1)/r as a cubic in q (tools/constants.py).
        let u = x.pow_u();
        let u2 = u.pow_u();
        let u3 = u2.pow_u();
        let six = |y: Self| (y.cyclo_square() * y).cyclo_square();
        let s = six(u);
        let t = six(u2);
        let z = six(six(u3));
        let common = z * t.cyclo_square() * t * s.cyclo_square();
        let c0 = (common * t.cyclo_square() * s * x.cyclo_square()).conj();
        let c1 = x * common.conj();
        let c2 = x * t;
        Some(c0 * (c1 * (c2 * x.frobenius()).frobenius()).frobenius())
    }
}
