//! BN254 Fr. Limbs are little endian and store x * 2^256 mod p.
use std::ops::{Add, Mul, Neg, Sub};

type Words = [u64; 4];

// Choice is one bit. Read all four words from both operands.
#[inline(always)]
fn choose(a: Words, b: Words, choice: bool) -> Words {
    let mask = 0u64.wrapping_sub(choice as u64);
    let mut out = [0; 4];
    for i in 0..4 {
        out[i] = a[i] ^ ((a[i] ^ b[i]) & mask);
    }
    out
}
pub const MODULUS: Words = [
    0x43e1f593f0000001,
    0x2833e84879b97091,
    0xb85045b68181585d,
    0x30644e72e131a029,
];
const R2: Words = [
    0x1bb8e645ae216da7,
    0x53fe3ab1e35c59e3,
    0x8c49833d53bb8085,
    0x0216d0b17f4e44a5,
];
const NEG_INV: u64 = 0xc2e1f593efffffff; // -1/p mod 2^64

#[derive(Copy, Clone, Debug, Eq)]
pub struct Fr(pub(crate) Words);

#[inline]
fn sum(a: Words, b: Words) -> Words {
    let mut out = [0; 4];
    let mut carry = 0u128;
    for i in 0..4 {
        let x = a[i] as u128 + b[i] as u128 + carry;
        out[i] = x as u64;
        carry = x >> 64;
    }
    out
}

#[inline]
fn difference(a: Words, b: Words) -> (Words, bool) {
    let mut out = [0; 4];
    let mut borrow = false;
    for i in 0..4 {
        let (v, first) = a[i].overflowing_sub(b[i]);
        let (w, second) = v.overflowing_sub(borrow as u64);
        out[i] = w;
        borrow = first | second;
    }
    (out, borrow)
}

#[inline]
fn reduce_once(a: Words) -> Words {
    let (d, borrowed) = difference(a, MODULUS);
    choose(d, a, borrowed)
}

#[cfg(any(not(target_arch = "wasm32"), feature = "wide-mul"))]
// Each product plus two words fits exactly in u128.
#[inline]
fn mac(x: u64, y: u64, z: u64, carry: u64) -> (u64, u64) {
    let v = x as u128 * y as u128 + z as u128 + carry as u128;
    (v as u64, (v >> 64) as u64)
}

// Each middle step is at most (2^32-1)^2 + 2*(2^32-1).
// Keep all four partial products in Wasm i64 instructions.
#[cfg(all(target_arch = "wasm32", not(feature = "wide-mul")))]
#[inline(always)]
fn mac(x: u64, y: u64, z: u64, carry: u64) -> (u64, u64) {
    const MASK: u64 = 0xffff_ffff;
    let (a, b) = (x & MASK, x >> 32);
    let (c, d) = (y & MASK, y >> 32);
    let lo = a * c + (z & MASK) + (carry & MASK);
    let mid = b * c + (lo >> 32) + (z >> 32);
    let upper = a * d + (mid & MASK) + (carry >> 32);
    (
        (upper << 32) | (lo & MASK),
        b * d + (mid >> 32) + (upper >> 32),
    )
}

// Integrated Montgomery multiplication. At each step add a*b[i], then
// m*p to clear the bottom word and divide by B = 2^64. If t < 2p,
// (t + a*(B-1) + p*(B-1))/B < 2p. Thus the combined high carries
// fit in a word, and one final subtraction suffices.
#[inline]
fn montgomery(a: Words, b: Words) -> Words {
    let mut t = [0u64; 4];
    for i in 0..4 {
        let (lo, mut carry) = mac(a[0], b[i], t[0], 0);
        let m = lo.wrapping_mul(NEG_INV);
        let (_, mut correction) = mac(m, MODULUS[0], lo, 0);
        for j in 1..4 {
            let (v, c) = mac(a[j], b[i], t[j], carry);
            carry = c;
            let (w, d) = mac(m, MODULUS[j], v, correction);
            correction = d;
            t[j - 1] = w;
        }
        t[3] = carry + correction;
    }
    reduce_once(t)
}

impl Add for Fr {
    type Output = Self;
    #[inline]
    fn add(self, other: Self) -> Self {
        Self(reduce_once(sum(self.0, other.0)))
    }
}
impl Sub for Fr {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        let (d, borrowed) = difference(self.0, other.0);
        // When borrowed, the carry out cancels the borrow.
        Self(choose(d, sum(d, MODULUS), borrowed))
    }
}
impl Neg for Fr {
    type Output = Self;
    fn neg(self) -> Self {
        Self::ZERO - self
    }
}
impl Mul for Fr {
    type Output = Self;
    #[inline]
    fn mul(self, other: Self) -> Self {
        Self(montgomery(self.0, other.0))
    }
}

impl PartialEq for Fr {
    fn eq(&self, other: &Self) -> bool {
        let mut diff = 0;
        for i in 0..4 {
            diff |= self.0[i] ^ other.0[i];
        }
        diff == 0
    }
}
impl Fr {
    #[inline]
    pub fn select(self, other: Self, choice: bool) -> Self {
        Self(choose(self.0, other.0, choice))
    }
    pub fn conditional_swap(a: &mut Self, b: &mut Self, choice: bool) {
        let x = *a;
        *a = x.select(*b, choice);
        *b = b.select(x, choice);
    }

    pub const ZERO: Self = Self([0; 4]);
    pub const ONE: Self = Self([
        0xac96341c4ffffffb,
        0x36fc76959f60cd29,
        0x666ea36f7879462e,
        0x0e0a77c19a07df2f,
    ]);

    // Share a Montgomery reduction across one matrix row (N <= 5).
    // The intermediate after division by B is below (N+1)*p. Keep
    // the possible extra bit in top. The final result is below
    // p + N*p^2 / 2^256 < 2p, so top is zero at the end.
    pub(crate) fn dot<const N: usize>(a: &[Self; N], b: &[Self]) -> Self {
        assert!(N <= 5 && b.len() >= N);
        let mut t = [0; 4];
        let mut top = 0u128;
        for i in 0..4 {
            for k in 0..N {
                let mut carry = 0;
                for j in 0..4 {
                    (t[j], carry) = mac(a[k].0[j], b[k].0[i], t[j], carry);
                }
                top += carry as u128;
            }
            let m = t[0].wrapping_mul(NEG_INV);
            let (_, mut carry) = mac(m, MODULUS[0], t[0], 0);
            for j in 1..4 {
                (t[j - 1], carry) = mac(m, MODULUS[j], t[j], carry);
            }
            top += carry as u128;
            t[3] = top as u64;
            top >>= 64;
        }
        Self(reduce_once(t))
    }

    pub fn from_u64(x: u64) -> Self {
        Self(montgomery([x, 0, 0, 0], R2))
    }

    #[inline]
    pub fn square(self) -> Self {
        // Accumulate each off-diagonal product once. The first nonzero
        // word is at index 1, and the largest carry lands in word 6.
        let a = self.0;
        let mut t = [0u64; 8];
        for i in 0..3 {
            let mut carry = 0;
            for j in i + 1..4 {
                (t[i + j], carry) = mac(a[i], a[j], t[i + j], carry);
            }
            t[i + 4] = carry;
        }
        for i in (1..8).rev() {
            t[i] = (t[i] << 1) | (t[i - 1] >> 63);
        }
        // Add the four diagonal products. Carry into the next pair is
        // a single bit. The complete square is below p^2.
        let mut bit = false;
        for i in 0..4 {
            let (low, high) = mac(a[i], a[i], t[2 * i], bit as u64);
            t[2 * i] = low;
            (t[2 * i + 1], bit) = t[2 * i + 1].overflowing_add(high);
        }
        // Cancel one low word at a time. Fold any carry out of t[i+4]
        // into the next iteration. (p^2 + (2^256-1)*p)/2^256 < 2p.
        for i in 0..4 {
            let m = t[i].wrapping_mul(NEG_INV);
            let mut carry = 0;
            for j in 0..4 {
                (t[i + j], carry) = mac(m, MODULUS[j], t[i + j], carry);
            }
            let high = t[i + 4] as u128 + carry as u128 + bit as u128;
            t[i + 4] = high as u64;
            bit = high >> 64 != 0;
        }
        Self(reduce_once([t[4], t[5], t[6], t[7]]))
    }

    /// Unsigned exponent in little-endian limb order.
    pub fn pow(self, exponent: [u64; 4]) -> Self {
        let mut acc = Self::ONE;
        let mut base = self;
        for i in 0..4 {
            for j in 0..64 {
                acc = acc.select(acc * base, ((exponent[i] >> j) & 1) != 0);
                base = base.square();
            }
        }
        acc
    }

    pub fn inverse_or_zero(self) -> Self {
        let mut exponent = MODULUS;
        exponent[0] -= 2;
        self.pow(exponent)
    }

    pub fn inverse(self) -> Option<Self> {
        let v = self.inverse_or_zero();
        (v != Self::ZERO).then_some(v)
    }

    pub(crate) fn checked_words(words: Words) -> (Self, bool) {
        (Self(montgomery(R2, words)), difference(words, MODULUS).1)
    }

    fn canonical(words: Words) -> Option<Self> {
        difference(words, MODULUS)
            .1
            .then_some(Self(montgomery(R2, words)))
    }

    /// Reduce an unsigned 256-bit big-endian value, as for a note secret.
    pub fn from_be_bytes_mod_order(bytes: [u8; 32]) -> Self {
        let mut words = [0u64; 4];
        for i in 0..32 {
            words[i / 8] |= (bytes[31 - i] as u64) << (8 * (i % 8));
        }
        // Only the first operand has to be below p in the bound above.
        Self(montgomery(R2, words))
    }

    pub fn from_le_bytes(bytes: [u8; 32]) -> Option<Self> {
        let mut words = [0u64; 4];
        for i in 0..32 {
            words[i / 8] |= (bytes[i] as u64) << (8 * (i % 8));
        }
        Self::canonical(words)
    }

    fn words(self) -> Words {
        montgomery(self.0, [1, 0, 0, 0])
    }

    pub fn to_le_bytes(self) -> [u8; 32] {
        let mut bytes = [0; 32];
        let words = self.words();
        for i in 0..32 {
            bytes[i] = (words[i / 8] >> (8 * (i % 8))) as u8;
        }
        bytes
    }

    /// Compatibility syntax. Length and the final validity flag are observable.
    pub fn from_decimal(text: &str) -> Option<Self> {
        let mut words = [0; 4];
        let mut valid = true;
        let mut seen = false;
        for (i, &byte) in text.as_bytes().iter().enumerate() {
            let digit = byte.wrapping_sub(b'0');
            let numeric = digit <= 9;
            valid &= numeric | ((i == 0) & (byte == b'+')) | (seen & (byte == b'_'));
            seen |= numeric;
            let mut carry = digit as u64;
            let mut next = [0; 4];
            for j in 0..4 {
                (next[j], carry) = mac(words[j], 10, carry, 0);
            }
            valid &= (!numeric) | (carry == 0);
            words = choose(words, next, numeric);
        }
        valid &= seen & difference(words, MODULUS).1;
        valid.then_some(Self(montgomery(R2, words)))
    }

    /// Always write all 77 digits, including leading zeros.
    pub fn decimal_fixed(self) -> [u8; 77] {
        let mut halves = [0u32; 8];
        let words = self.words();
        for j in 0..4 {
            halves[j * 2] = words[j] as u32;
            halves[j * 2 + 1] = (words[j] >> 32) as u32;
        }
        let mut out = [0; 77];
        for i in (0..77).rev() {
            let mut remainder = 0u64;
            for j in (0..8).rev() {
                let v = (remainder << 32) | halves[j] as u64;
                halves[j] = (v / 10) as u32;
                remainder = v % 10;
            }
            out[i] = b'0' + remainder as u8;
        }
        out
    }

    /// Minimal public representation. Use decimal_fixed for secrets.
    pub fn write_decimal(self, out: &mut [u8; 77]) -> &str {
        *out = self.decimal_fixed();
        let mut start = 0;
        while start < 76 && out[start] == b'0' {
            start += 1;
        }
        std::str::from_utf8(&out[start..]).unwrap_or("")
    }

    pub fn to_decimal(self) -> String {
        String::from(self.write_decimal(&mut [0; 77]))
    }
}
