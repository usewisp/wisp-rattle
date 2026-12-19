//! SHA-256, HMAC with precompressed pads, and legacy Keccak-256.
const IV: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];
const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];
fn compress(state: &mut [u32; 8], chunk: &[u8]) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = u32::from_be_bytes(chunk[4 * i..4 * i + 4].try_into().unwrap());
    }
    for i in 16..64 {
        let x = w[i - 15];
        let y = w[i - 2];
        w[i] = w[i - 16]
            .wrapping_add(w[i - 7])
            .wrapping_add(x.rotate_right(7) ^ x.rotate_right(18) ^ (x >> 3))
            .wrapping_add(y.rotate_right(17) ^ y.rotate_right(19) ^ (y >> 10));
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
    for i in 0..64 {
        let t = h
            .wrapping_add(e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25))
            .wrapping_add((e & f) ^ (!e & g))
            .wrapping_add(K[i])
            .wrapping_add(w[i]);
        let u = (a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22))
            .wrapping_add((a & b) ^ ((a ^ b) & c));
        h = g;
        g = f;
        f = e;
        e = d.wrapping_add(t);
        d = c;
        c = b;
        b = a;
        a = t.wrapping_add(u);
    }
    let result = [a, b, c, d, e, f, g, h];
    for i in 0..8 {
        state[i] = state[i].wrapping_add(result[i]);
    }
}
fn finish(mut state: [u32; 8], prefix: u64, mut data: &[u8]) -> [u8; 32] {
    let bits = prefix.wrapping_add(data.len() as u64).wrapping_mul(8);
    while data.len() >= 64 {
        compress(&mut state, &data[..64]);
        data = &data[64..];
    }
    let mut end = [0; 64];
    end[..data.len()].copy_from_slice(data);
    end[data.len()] = 128;
    if data.len() >= 56 {
        compress(&mut state, &end);
        end = [0; 64];
    }
    end[56..].copy_from_slice(&bits.to_be_bytes());
    compress(&mut state, &end);
    let mut out = [0; 32];
    for i in 0..8 {
        out[4 * i..4 * i + 4].copy_from_slice(&state[i].to_be_bytes());
    }
    out
}
pub fn sha256(data: &[u8]) -> [u8; 32] {
    finish(IV, 0, data)
}
pub struct Hmac {
    inner: [u32; 8],
    outer: [u32; 8],
}
impl Hmac {
    pub fn new(key: &[u8]) -> Self {
        let mut pad = [0; 64];
        if key.len() > 64 {
            pad[..32].copy_from_slice(&sha256(key));
        } else {
            pad[..key.len()].copy_from_slice(key);
        }
        let mut inner = IV;
        let mut outer = IV;
        for i in 0..64 {
            pad[i] ^= 0x36;
        }
        compress(&mut inner, &pad);
        for i in 0..64 {
            pad[i] ^= 0x36 ^ 0x5c;
        }
        compress(&mut outer, &pad);
        pad.fill(0);
        std::hint::black_box(&pad);
        Self { inner, outer }
    }
    pub fn tag_iv(&self, iv: [u8; 16], data: &[u8]) -> [u8; 32] {
        let mut first = [0; 64];
        first[..16].copy_from_slice(&iv);
        if data.len() < 48 {
            first[16..16 + data.len()].copy_from_slice(data);
            return self.tag(&first[..16 + data.len()]);
        }
        first[16..].copy_from_slice(&data[..48]);
        let mut state = self.inner;
        compress(&mut state, &first);
        finish(self.outer, 64, &finish(state, 128, &data[48..]))
    }
    pub fn tag(&self, data: &[u8]) -> [u8; 32] {
        finish(self.outer, 64, &finish(self.inner, 64, data))
    }
}

fn permute(a: &mut [u64; 25]) {
    const ROT: [u32; 25] = [
        0, 1, 62, 28, 27, 36, 44, 6, 55, 20, 3, 10, 43, 25, 39, 41, 45, 15, 21, 8, 18, 2, 61, 56,
        14,
    ];
    for rc in [
        1,
        0x8082,
        0x800000000000808a,
        0x8000000080008000,
        0x808b,
        0x80000001,
        0x8000000080008081,
        0x8000000000008009,
        0x8a,
        0x88,
        0x80008009,
        0x8000000a,
        0x8000808b,
        0x800000000000008b,
        0x8000000000008089,
        0x8000000000008003,
        0x8000000000008002,
        0x8000000000000080,
        0x800a,
        0x800000008000000a,
        0x8000000080008081,
        0x8000000000008080,
        0x80000001,
        0x8000000080008008,
    ] {
        let mut c = [0; 5];
        for x in 0..5 {
            c[x] = a[x] ^ a[x + 5] ^ a[x + 10] ^ a[x + 15] ^ a[x + 20];
        }
        let mut b = [0; 25];
        for x in 0..5 {
            let d = c[(x + 4) % 5] ^ c[(x + 1) % 5].rotate_left(1);
            for y in 0..5 {
                let i = x + 5 * y;
                b[y + 5 * ((2 * x + 3 * y) % 5)] = (a[i] ^ d).rotate_left(ROT[i]);
            }
        }
        for y in 0..5 {
            for x in 0..5 {
                a[x + 5 * y] = b[x + 5 * y] ^ (!b[(x + 1) % 5 + 5 * y] & b[(x + 2) % 5 + 5 * y]);
            }
        }
        a[0] ^= rc;
    }
}
pub fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut a = [0u64; 25];
    let mut pos = 0;
    for i in 0..data.len() {
        a[pos / 8] ^= (data[i] as u64) << (8 * (pos % 8));
        pos += 1;
        if pos == 136 {
            permute(&mut a);
            pos = 0;
        }
    }
    a[pos / 8] ^= 1u64 << (8 * (pos % 8));
    a[16] ^= 1 << 63;
    permute(&mut a);
    let mut out = [0; 32];
    for i in 0..4 {
        out[8 * i..8 * i + 8].copy_from_slice(&a[i].to_le_bytes());
    }
    out
}

impl Drop for Hmac {
    fn drop(&mut self) {
        self.inner.fill(0);
        self.outer.fill(0);
        std::hint::black_box((&self.inner, &self.outer));
    }
}
