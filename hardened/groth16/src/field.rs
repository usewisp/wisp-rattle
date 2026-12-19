// Shared arithmetic for reduced residues modulo either BN254 prime.
type Words = [u64; 4];

// Choice is one bit. Read all four words from both operands.
#[inline(always)]
pub(crate) fn choose(a: Words, b: Words, choice: bool) -> Words {
    let mask = 0u64.wrapping_sub(choice as u64);
    let mut out = [0; 4];
    for i in 0..4 {
        out[i] = a[i] ^ ((a[i] ^ b[i]) & mask);
    }
    out
}

#[inline(always)]
pub(crate) fn sum(a: Words, b: Words) -> Words {
    let mut out = [0; 4];
    let mut carry = false;
    for i in 0..4 {
        (out[i], carry) = a[i].carrying_add(b[i], carry);
    }
    out
}

#[inline(always)]
pub(crate) fn diff(a: Words, b: Words) -> (Words, bool) {
    let mut out = [0; 4];
    let mut borrow = false;
    for i in 0..4 {
        (out[i], borrow) = a[i].borrowing_sub(b[i], borrow);
    }
    (out, borrow)
}

#[inline(always)]
pub(crate) fn reduce(a: Words, p: Words) -> Words {
    let (d, borrow) = diff(a, p);
    choose(d, a, borrow)
}

// Coarsely integrated operand scanning. Each step takes
// (t + a * digit + m * p) / 2^64, choosing m to cancel the low word.
// t stays below 2p for reduced inputs, or 3p for the Fq2 sums. Both fit.
// Each multiply-add is bounded by (2^64-1)^2 + 2*(2^64-1).
#[cfg(any(not(target_arch = "wasm32"), feature = "wasm-u128"))]
#[inline(always)]
pub(crate) fn mont(a: Words, b: Words, p: Words, inv: u64) -> Words {
    let mut t = [0; 4];
    for digit in b {
        let mut c = 0u128;
        for j in 0..4 {
            let v = a[j] as u128 * digit as u128 + t[j] as u128 + c;
            t[j] = v as u64;
            c = v >> 64;
        }
        let m = t[0].wrapping_mul(inv) as u128;
        let mut d = (m * p[0] as u128 + t[0] as u128) >> 64;
        for j in 1..4 {
            let v = m * p[j] as u128 + t[j] as u128 + d;
            t[j - 1] = v as u64;
            d = v >> 64;
        }
        t[3] = (c + d) as u64;
    }
    reduce(t, p)
}

// Six off-diagonal products, doubled together, plus the four diagonal
// squares. The full square is below p². REDC adds less than p*2^256,
// so the discarded ninth limb is always zero.
#[cfg(any(not(target_arch = "wasm32"), feature = "wasm-u128"))]
#[inline(always)]
pub(crate) fn square(a: Words, p: Words, inv: u64) -> Words {
    let mut t = [0u64; 8];
    for i in 0..3 {
        let mut carry = 0u128;
        for j in i + 1..4 {
            let v = a[i] as u128 * a[j] as u128 + t[i + j] as u128 + carry;
            t[i + j] = v as u64;
            carry = v >> 64;
        }
        t[i + 4] = carry as u64;
    }
    for i in (1..8).rev() {
        t[i] = (t[i] << 1) | (t[i - 1] >> 63);
    }
    let mut carry = 0u128;
    for i in 0..4 {
        let v = a[i] as u128 * a[i] as u128 + t[2 * i] as u128 + carry;
        t[2 * i] = v as u64;
        let u = (v >> 64) + t[2 * i + 1] as u128;
        t[2 * i + 1] = u as u64;
        carry = u >> 64;
    }
    let mut high = 0u128;
    for i in 0..4 {
        let m = t[i].wrapping_mul(inv) as u128;
        let mut c = 0u128;
        for j in 0..4 {
            let v = m * p[j] as u128 + t[i + j] as u128 + c;
            t[i + j] = v as u64;
            c = v >> 64;
        }
        let v = c + t[i + 4] as u128 + high;
        t[i + 4] = v as u64;
        high = v >> 64;
    }
    reduce([t[4], t[5], t[6], t[7]], p)
}

// Same R = 2^256 as the native path. Eight 32-bit digits keep every
// product plus accumulator plus carry within one wasm i64.
#[cfg(all(target_arch = "wasm32", not(feature = "wasm-u128")))]
#[inline(always)]
pub(crate) fn mont(a: Words, b: Words, p: Words, inv: u64) -> Words {
    fn split(a: Words) -> [u32; 8] {
        let mut d = [0; 8];
        for i in 0..4 {
            d[2 * i] = a[i] as u32;
            d[2 * i + 1] = (a[i] >> 32) as u32;
        }
        d
    }
    let a = split(a);
    let modulus = split(p);
    let mut t = [0u32; 8];
    for digit in split(b) {
        let mut c = 0u64;
        for j in 0..8 {
            let v = a[j] as u64 * digit as u64 + t[j] as u64 + c;
            t[j] = v as u32;
            c = v >> 32;
        }
        let m = t[0].wrapping_mul(inv as u32) as u64;
        let mut d = (m * modulus[0] as u64 + t[0] as u64) >> 32;
        for j in 1..8 {
            let v = m * modulus[j] as u64 + t[j] as u64 + d;
            t[j - 1] = v as u32;
            d = v >> 32;
        }
        t[7] = (c + d) as u32;
    }
    let mut out = [0; 4];
    for i in 0..4 {
        out[i] = t[2 * i] as u64 | ((t[2 * i + 1] as u64) << 32);
    }
    reduce(out, p)
}

#[cfg(all(target_arch = "wasm32", not(feature = "wasm-u128")))]
#[inline(always)]
pub(crate) fn square(a: Words, p: Words, inv: u64) -> Words {
    mont(a, a, p, inv)
}

pub(crate) fn decode(bytes: &[u8]) -> Option<Words> {
    if bytes.len() != 32 {
        return None;
    }
    let mut out = [0; 4];
    for i in 0..4 {
        let mut word = [0; 8];
        word.copy_from_slice(&bytes[i * 8..i * 8 + 8]);
        out[i] = u64::from_le_bytes(word);
    }
    Some(out)
}
pub(crate) fn encode(a: Words) -> [u8; 32] {
    let mut out = [0; 32];
    for i in 0..4 {
        out[i * 8..i * 8 + 8].copy_from_slice(&a[i].to_le_bytes());
    }
    out
}

// Arguments are the type name, prime, -p⁻¹ mod 2^64, R and R² mod p.
macro_rules! prime_field {
    ($name:ident,$p:expr,$inv:expr,$r:expr,$r2:expr $(,)?) => {
        use crate::field;
        #[derive(Clone, Copy, Debug, Eq)]
        pub struct $name([u64; 4]);
        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                let mut diff = 0;
                for i in 0..4 {
                    diff |= self.0[i] ^ other.0[i];
                }
                diff == 0
            }
        }
        impl $name {
            #[inline]
            pub fn select(self, other: Self, choice: bool) -> Self {
                Self(field::choose(self.0, other.0, choice))
            }
            pub fn conditional_swap(a: &mut Self, b: &mut Self, choice: bool) {
                let x = *a;
                *a = x.select(*b, choice);
                *b = b.select(x, choice);
            }

            const INV: u64 = $inv;
            pub const MODULUS: [u64; 4] = $p;
            pub const ZERO: Self = Self([0; 4]);
            pub const ONE: Self = Self($r);
            pub fn from_u64(n: u64) -> Self {
                Self(field::mont([n, 0, 0, 0], $r2, $p, Self::INV))
            }
            pub fn from_montgomery(bytes: &[u8]) -> Option<Self> {
                let n = field::decode(bytes)?;
                if field::diff(n, $p).1 {
                    Some(Self(n))
                } else {
                    None
                }
            }
            pub fn to_montgomery(self) -> [u8; 32] {
                field::encode(self.0)
            }
            pub fn from_le_bytes(bytes: &[u8]) -> Option<Self> {
                let (value, valid) = Self::decode_checked(bytes)?;
                valid.then_some(value)
            }
            pub(crate) fn decode_checked(bytes: &[u8]) -> Option<(Self, bool)> {
                let n = field::decode(bytes)?;
                Some((
                    Self(field::mont($r2, n, $p, Self::INV)),
                    field::diff(n, $p).1,
                ))
            }
            pub fn limbs(self) -> [u64; 4] {
                field::mont(self.0, [1, 0, 0, 0], $p, Self::INV)
            }
            pub fn to_le_bytes(self) -> [u8; 32] {
                field::encode(self.limbs())
            }
            #[inline]
            pub fn square(self) -> Self {
                Self(field::square(self.0, $p, Self::INV))
            }
            pub fn pow(self, exp: [u64; 4]) -> Self {
                let mut v = Self::ONE;
                for i in (0..256).rev() {
                    v = v.square();
                    v = v.select(v * self, ((exp[i / 64] >> (i % 64)) & 1) != 0);
                }
                v
            }
            pub fn inverse_or_zero(self) -> Self {
                self.pow(field::diff($p, [2, 0, 0, 0]).0)
            }
            pub fn inverse(self) -> Option<Self> {
                let v = self.inverse_or_zero();
                (v != Self::ZERO).then_some(v)
            }
        }
        impl std::ops::Add for $name {
            type Output = Self;
            #[inline]
            fn add(self, b: Self) -> Self {
                Self(field::reduce(field::sum(self.0, b.0), $p))
            }
        }
        impl std::ops::Sub for $name {
            type Output = Self;
            #[inline]
            fn sub(self, b: Self) -> Self {
                let (d, borrow) = field::diff(self.0, b.0);
                Self(field::choose(d, field::sum(d, $p), borrow))
            }
        }
        impl std::ops::Neg for $name {
            type Output = Self;
            #[inline]
            fn neg(self) -> Self {
                Self::ZERO - self
            }
        }
        impl std::ops::Mul for $name {
            type Output = Self;
            #[inline]
            fn mul(self, b: Self) -> Self {
                Self(field::mont(self.0, b.0, $p, Self::INV))
            }
        }
    };
}
