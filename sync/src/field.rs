//! BN254 Fr. Limbs are little endian and store x * 2^256 mod p.
use std::ops::{Add, Mul, Neg, Sub};

type Words = [u64; 4];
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

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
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
    let mask = 0u64.wrapping_sub(borrowed as u64);
    let mut out = [0; 4];
    for i in 0..4 {
        out[i] = (a[i] & mask) | (d[i] & !mask);
    }
    out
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
        Self(if borrowed { sum(d, MODULUS) } else { d })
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

impl Fr {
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
                if (exponent[i] >> j) & 1 == 1 {
                    acc = acc * base;
                }
                base = base.square();
            }
        }
        acc
    }

    pub fn inverse(self) -> Option<Self> {
        if self == Self::ZERO {
            return None;
        }
        let mut exponent = MODULUS;
        exponent[0] -= 2;
        Some(self.pow(exponent))
    }

    fn canonical(words: Words) -> Option<Self> {
        if !difference(words, MODULUS).1 {
            return None;
        }
        Some(Self(montgomery(words, R2)))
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

    /// Accept the unsigned decimal syntax used by the reference BigUint parser.
    pub fn from_decimal(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        let mut i = 0;
        if !bytes.is_empty() && bytes[0] == b'+' {
            i = 1;
        }
        if i == bytes.len() || bytes[i] == b'_' {
            return None;
        }
        let mut words = [0u64; 4];
        while i < bytes.len() {
            // Both 10^19 and a 19-digit chunk fit in one limb.
            let mut chunk = 0u64;
            let mut scale = 1u64;
            while i < bytes.len() && scale < 10_000_000_000_000_000_000 {
                let b = bytes[i];
                i += 1;
                if b == b'_' {
                    continue;
                }
                if b < b'0' || b > b'9' {
                    return None;
                }
                chunk = chunk * 10 + (b - b'0') as u64;
                scale *= 10;
            }
            for j in 0..4 {
                (words[j], chunk) = mac(words[j], scale, chunk, 0);
            }
            if chunk != 0 {
                return None;
            }
        }
        Self::canonical(words)
    }

    /// Write right-aligned ASCII digits, returning the occupied suffix.
    pub fn write_decimal(self, out: &mut [u8; 77]) -> &str {
        let words = self.words();
        let mut halves = [0u32; 8];
        for j in 0..4 {
            halves[j * 2] = words[j] as u32;
            halves[j * 2 + 1] = (words[j] >> 32) as u32;
        }
        let mut len = 8;
        let mut start = 77;
        loop {
            // Divide significant half-words by 10^9 to avoid u128 division.
            // The remainder stays below 2^30 before each shift.
            let mut digits = 0u64;
            for j in (0..len).rev() {
                let v = (digits << 32) | halves[j] as u64;
                halves[j] = (v / 1_000_000_000) as u32;
                digits = v % 1_000_000_000;
            }
            while len > 0 && halves[len - 1] == 0 {
                len -= 1;
            }
            for _ in 0..9 {
                start -= 1;
                out[start] = b'0' + (digits % 10) as u8;
                digits /= 10;
                if digits == 0 && len == 0 {
                    return std::str::from_utf8(&out[start..]).unwrap();
                }
            }
        }
    }

    pub fn to_decimal(self) -> String {
        String::from(self.write_decimal(&mut [0; 77]))
    }
}
