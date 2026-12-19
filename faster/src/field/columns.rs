// Regenerate with python3 tools/limbs.py and cargo fmt.
// Base B = 2^W. Column i of a*b + m*p depends only on m[0..i)
// until cancellation. We propagate one carry per column, keeping
// R = 2^256 by shortening the ninth cancellation digit.
// At W=30 columns 0..7 have <=16 products, bounded with carry by
// 16*(B-1)*B. Column 8 has 14 full products and four short ones.
// At W=29 even 18 full products fit. See the generator's bound check.
use super::{Words, reduce};
#[cfg(feature = "radix29")]
const W: usize = 29;
#[cfg(not(feature = "radix29"))]
const W: usize = 30;

#[inline(always)]
fn digit(v: Words, i: usize) -> u64 {
    let bit = i * W;
    let j = bit / 64;
    let s = bit % 64;
    let mut x = v[j] >> s;
    if s + W > 64 && j < 3 {
        x |= v[j + 1] << (64 - s)
    }
    x & ((1 << W) - 1)
}

#[inline(always)]
pub(super) fn product<const SQUARE: bool>(a: Words, b: Words, p: Words, inv: u64) -> Words {
    let mask = (1u64 << W) - 1;
    let last = (1u64 << (256 - 8 * W)) - 1;
    let a0 = digit(a, 0);
    let a1 = digit(a, 1);
    let a2 = digit(a, 2);
    let a3 = digit(a, 3);
    let a4 = digit(a, 4);
    let a5 = digit(a, 5);
    let a6 = digit(a, 6);
    let a7 = digit(a, 7);
    let a8 = digit(a, 8);
    let b0 = digit(b, 0);
    let b1 = digit(b, 1);
    let b2 = digit(b, 2);
    let b3 = digit(b, 3);
    let b4 = digit(b, 4);
    let b5 = digit(b, 5);
    let b6 = digit(b, 6);
    let b7 = digit(b, 7);
    let b8 = digit(b, 8);
    let p0 = digit(p, 0);
    let p1 = digit(p, 1);
    let p2 = digit(p, 2);
    let p3 = digit(p, 3);
    let p4 = digit(p, 4);
    let p5 = digit(p, 5);
    let p6 = digit(p, 6);
    let p7 = digit(p, 7);
    let p8 = digit(p, 8);
    let v = if SQUARE { a0 * a0 } else { a0 * b0 };
    let m0 = v.wrapping_mul(inv) & mask;
    let t0 = v + m0 * p0;
    let v = (if SQUARE {
        a0 * a1 * 2
    } else {
        a0 * b1 + a1 * b0
    }) + (t0 >> W)
        + m0 * p1;
    let m1 = v.wrapping_mul(inv) & mask;
    let t1 = v + m1 * p0;
    let v = (if SQUARE {
        a0 * a2 * 2 + a1 * a1
    } else {
        a0 * b2 + a1 * b1 + a2 * b0
    }) + (t1 >> W)
        + m0 * p2
        + m1 * p1;
    let m2 = v.wrapping_mul(inv) & mask;
    let t2 = v + m2 * p0;
    let v = (if SQUARE {
        a0 * a3 * 2 + a1 * a2 * 2
    } else {
        a0 * b3 + a1 * b2 + a2 * b1 + a3 * b0
    }) + (t2 >> W)
        + m0 * p3
        + m1 * p2
        + m2 * p1;
    let m3 = v.wrapping_mul(inv) & mask;
    let t3 = v + m3 * p0;
    let v = (if SQUARE {
        a0 * a4 * 2 + a1 * a3 * 2 + a2 * a2
    } else {
        a0 * b4 + a1 * b3 + a2 * b2 + a3 * b1 + a4 * b0
    }) + (t3 >> W)
        + m0 * p4
        + m1 * p3
        + m2 * p2
        + m3 * p1;
    let m4 = v.wrapping_mul(inv) & mask;
    let t4 = v + m4 * p0;
    let v = (if SQUARE {
        a0 * a5 * 2 + a1 * a4 * 2 + a2 * a3 * 2
    } else {
        a0 * b5 + a1 * b4 + a2 * b3 + a3 * b2 + a4 * b1 + a5 * b0
    }) + (t4 >> W)
        + m0 * p5
        + m1 * p4
        + m2 * p3
        + m3 * p2
        + m4 * p1;
    let m5 = v.wrapping_mul(inv) & mask;
    let t5 = v + m5 * p0;
    let v = (if SQUARE {
        a0 * a6 * 2 + a1 * a5 * 2 + a2 * a4 * 2 + a3 * a3
    } else {
        a0 * b6 + a1 * b5 + a2 * b4 + a3 * b3 + a4 * b2 + a5 * b1 + a6 * b0
    }) + (t5 >> W)
        + m0 * p6
        + m1 * p5
        + m2 * p4
        + m3 * p3
        + m4 * p2
        + m5 * p1;
    let m6 = v.wrapping_mul(inv) & mask;
    let t6 = v + m6 * p0;
    let v = (if SQUARE {
        a0 * a7 * 2 + a1 * a6 * 2 + a2 * a5 * 2 + a3 * a4 * 2
    } else {
        a0 * b7 + a1 * b6 + a2 * b5 + a3 * b4 + a4 * b3 + a5 * b2 + a6 * b1 + a7 * b0
    }) + (t6 >> W)
        + m0 * p7
        + m1 * p6
        + m2 * p5
        + m3 * p4
        + m4 * p3
        + m5 * p2
        + m6 * p1;
    let m7 = v.wrapping_mul(inv) & mask;
    let t7 = v + m7 * p0;
    let v = (if SQUARE {
        a0 * a8 * 2 + a1 * a7 * 2 + a2 * a6 * 2 + a3 * a5 * 2 + a4 * a4
    } else {
        a0 * b8 + a1 * b7 + a2 * b6 + a3 * b5 + a4 * b4 + a5 * b3 + a6 * b2 + a7 * b1 + a8 * b0
    }) + (t7 >> W)
        + m0 * p8
        + m1 * p7
        + m2 * p6
        + m3 * p5
        + m4 * p4
        + m5 * p3
        + m6 * p2
        + m7 * p1;
    let m8 = v.wrapping_mul(inv) & last;
    let t8 = v + m8 * p0;
    let v = (if SQUARE {
        a1 * a8 * 2 + a2 * a7 * 2 + a3 * a6 * 2 + a4 * a5 * 2
    } else {
        a1 * b8 + a2 * b7 + a3 * b6 + a4 * b5 + a5 * b4 + a6 * b3 + a7 * b2 + a8 * b1
    }) + (t8 >> W)
        + m1 * p8
        + m2 * p7
        + m3 * p6
        + m4 * p5
        + m5 * p4
        + m6 * p3
        + m7 * p2
        + m8 * p1;
    let t9 = v;
    let v = (if SQUARE {
        a2 * a8 * 2 + a3 * a7 * 2 + a4 * a6 * 2 + a5 * a5
    } else {
        a2 * b8 + a3 * b7 + a4 * b6 + a5 * b5 + a6 * b4 + a7 * b3 + a8 * b2
    }) + (t9 >> W)
        + m2 * p8
        + m3 * p7
        + m4 * p6
        + m5 * p5
        + m6 * p4
        + m7 * p3
        + m8 * p2;
    let t10 = v;
    let v = (if SQUARE {
        a3 * a8 * 2 + a4 * a7 * 2 + a5 * a6 * 2
    } else {
        a3 * b8 + a4 * b7 + a5 * b6 + a6 * b5 + a7 * b4 + a8 * b3
    }) + (t10 >> W)
        + m3 * p8
        + m4 * p7
        + m5 * p6
        + m6 * p5
        + m7 * p4
        + m8 * p3;
    let t11 = v;
    let v = (if SQUARE {
        a4 * a8 * 2 + a5 * a7 * 2 + a6 * a6
    } else {
        a4 * b8 + a5 * b7 + a6 * b6 + a7 * b5 + a8 * b4
    }) + (t11 >> W)
        + m4 * p8
        + m5 * p7
        + m6 * p6
        + m7 * p5
        + m8 * p4;
    let t12 = v;
    let v = (if SQUARE {
        a5 * a8 * 2 + a6 * a7 * 2
    } else {
        a5 * b8 + a6 * b7 + a7 * b6 + a8 * b5
    }) + (t12 >> W)
        + m5 * p8
        + m6 * p7
        + m7 * p6
        + m8 * p5;
    let t13 = v;
    let v = (if SQUARE {
        a6 * a8 * 2 + a7 * a7
    } else {
        a6 * b8 + a7 * b7 + a8 * b6
    }) + (t13 >> W)
        + m6 * p8
        + m7 * p7
        + m8 * p6;
    let t14 = v;
    let v = (if SQUARE {
        a7 * a8 * 2
    } else {
        a7 * b8 + a8 * b7
    }) + (t14 >> W)
        + m7 * p8
        + m8 * p7;
    let t15 = v;
    let v = (if SQUARE { a8 * a8 } else { a8 * b8 }) + (t15 >> W) + m8 * p8;
    let t16 = v;
    let mut r = [0u64; 4];
    let x = t8 & mask;
    r[0] = x >> (256 - 8 * W);
    let x = t9 & mask;
    let bit = 9 * W - 256;
    let j = bit / 64;
    let s = bit % 64;
    r[j] |= x << s;
    if s + W > 64 && j < 3 {
        r[j + 1] |= x >> (64 - s)
    }
    let x = t10 & mask;
    let bit = 10 * W - 256;
    let j = bit / 64;
    let s = bit % 64;
    r[j] |= x << s;
    if s + W > 64 && j < 3 {
        r[j + 1] |= x >> (64 - s)
    }
    let x = t11 & mask;
    let bit = 11 * W - 256;
    let j = bit / 64;
    let s = bit % 64;
    r[j] |= x << s;
    if s + W > 64 && j < 3 {
        r[j + 1] |= x >> (64 - s)
    }
    let x = t12 & mask;
    let bit = 12 * W - 256;
    let j = bit / 64;
    let s = bit % 64;
    r[j] |= x << s;
    if s + W > 64 && j < 3 {
        r[j + 1] |= x >> (64 - s)
    }
    let x = t13 & mask;
    let bit = 13 * W - 256;
    let j = bit / 64;
    let s = bit % 64;
    r[j] |= x << s;
    if s + W > 64 && j < 3 {
        r[j + 1] |= x >> (64 - s)
    }
    let x = t14 & mask;
    let bit = 14 * W - 256;
    let j = bit / 64;
    let s = bit % 64;
    r[j] |= x << s;
    if s + W > 64 && j < 3 {
        r[j + 1] |= x >> (64 - s)
    }
    let x = t15 & mask;
    let bit = 15 * W - 256;
    let j = bit / 64;
    let s = bit % 64;
    r[j] |= x << s;
    if s + W > 64 && j < 3 {
        r[j + 1] |= x >> (64 - s)
    }
    let x = t16;
    let bit = 16 * W - 256;
    let j = bit / 64;
    let s = bit % 64;
    r[j] |= x << s;
    reduce(r, p)
}
