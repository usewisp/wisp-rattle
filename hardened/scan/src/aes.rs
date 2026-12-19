//! Bitsliced AES encryption for CTR and GCM. Each plane holds the same
//! bit of all 16 bytes. Within a plane, one nibble is one column.
type Planes = [u16; 8];

fn planes(x: &[u8]) -> Planes {
    let mut q = [0; 8];
    for i in 0..x.len() {
        for j in 0..8 {
            q[j] |= (((x[i] >> j) & 1) as u16) << i;
        }
    }
    q
}
fn bytes(q: Planes) -> [u8; 16] {
    let mut x = [0; 16];
    for i in 0..16 {
        for j in 0..8 {
            x[i] |= (((q[j] >> i) & 1) as u8) << j;
        }
    }
    x
}

// Boyar–Peralta depth-16 AES S-box Boolean circuit. x0 and s0 are MSBs.
fn sub(q: Planes) -> Planes {
    let [x7, x6, x5, x4, x3, x2, x1, x0] = q;
    let y14 = x3 ^ x5;
    let y13 = x0 ^ x6;
    let y9 = x0 ^ x3;
    let y8 = x0 ^ x5;
    let t0 = x1 ^ x2;
    let y1 = t0 ^ x7;
    let y4 = y1 ^ x3;
    let y12 = y13 ^ y14;
    let y2 = y1 ^ x0;
    let y5 = y1 ^ x6;
    let y3 = y5 ^ y8;
    let t1 = x4 ^ y12;
    let y15 = t1 ^ x5;
    let y20 = t1 ^ x1;
    let y6 = y15 ^ x7;
    let y10 = y15 ^ t0;
    let y11 = y20 ^ y9;
    let y7 = x7 ^ y11;
    let y17 = y10 ^ y11;
    let y19 = y10 ^ y8;
    let y16 = t0 ^ y11;
    let y21 = y13 ^ y16;
    let y18 = x0 ^ y16;
    let t2 = y12 & y15;
    let t3 = y3 & y6;
    let t4 = t3 ^ t2;
    let t5 = y4 & x7;
    let t6 = t5 ^ t2;
    let t7 = y13 & y16;
    let t8 = y5 & y1;
    let t9 = t8 ^ t7;
    let t10 = y2 & y7;
    let t11 = t10 ^ t7;
    let t12 = y9 & y11;
    let t13 = y14 & y17;
    let t14 = t13 ^ t12;
    let t15 = y8 & y10;
    let t16 = t15 ^ t12;
    let t17 = t4 ^ t14;
    let t18 = t6 ^ t16;
    let t19 = t9 ^ t14;
    let t20 = t11 ^ t16;
    let t21 = t17 ^ y20;
    let t22 = t18 ^ y19;
    let t23 = t19 ^ y21;
    let t24 = t20 ^ y18;
    let t25 = t21 ^ t22;
    let t26 = t21 & t23;
    let t27 = t24 ^ t26;
    let t28 = t25 & t27;
    let t29 = t28 ^ t22;
    let t30 = t23 ^ t24;
    let t31 = t22 ^ t26;
    let t32 = t31 & t30;
    let t33 = t32 ^ t24;
    let t34 = t23 ^ t33;
    let t35 = t27 ^ t33;
    let t36 = t24 & t35;
    let t37 = t36 ^ t34;
    let t38 = t27 ^ t36;
    let t39 = t29 & t38;
    let t40 = t25 ^ t39;
    let t41 = t40 ^ t37;
    let t42 = t29 ^ t33;
    let t43 = t29 ^ t40;
    let t44 = t33 ^ t37;
    let t45 = t42 ^ t41;
    let z0 = t44 & y15;
    let z1 = t37 & y6;
    let z2 = t33 & x7;
    let z3 = t43 & y16;
    let z4 = t40 & y1;
    let z5 = t29 & y7;
    let z6 = t42 & y11;
    let z7 = t45 & y17;
    let z8 = t41 & y10;
    let z9 = t44 & y12;
    let z10 = t37 & y3;
    let z11 = t33 & y4;
    let z12 = t43 & y13;
    let z13 = t40 & y5;
    let z14 = t29 & y2;
    let z15 = t42 & y9;
    let z16 = t45 & y14;
    let z17 = t41 & y8;
    let t46 = z15 ^ z16;
    let t47 = z10 ^ z11;
    let t48 = z5 ^ z13;
    let t49 = z9 ^ z10;
    let t50 = z2 ^ z12;
    let t51 = z2 ^ z5;
    let t52 = z7 ^ z8;
    let t53 = z0 ^ z3;
    let t54 = z6 ^ z7;
    let t55 = z16 ^ z17;
    let t56 = z12 ^ t48;
    let t57 = t50 ^ t53;
    let t58 = z4 ^ t46;
    let t59 = z3 ^ t54;
    let t60 = t46 ^ t57;
    let t61 = z14 ^ t57;
    let t62 = t52 ^ t58;
    let t63 = t49 ^ t58;
    let t64 = z4 ^ t59;
    let t65 = t61 ^ t62;
    let t66 = z1 ^ t63;
    let s0 = t59 ^ t63;
    let s6 = t56 ^ !t62;
    let s7 = t48 ^ !t60;
    let t67 = t64 ^ t65;
    let s3 = t53 ^ t66;
    let s4 = t51 ^ t66;
    let s5 = t47 ^ t65;
    let s1 = t64 ^ !s3;
    let s2 = t55 ^ !t67;
    [s7, s6, s5, s4, s3, s2, s1, s0]
}

fn mix(q: &mut Planes) {
    // a_i XOR column parity XOR xtime(a_i XOR a_(i+1))
    let mut d = [0; 8];
    for j in 0..8 {
        let a = q[j];
        let b = a ^ ((a >> 1) & 0x7777) ^ ((a << 3) & 0x8888);
        d[j] = b;
        q[j] ^= b ^ ((b >> 2) & 0x3333) ^ ((b << 2) & 0xcccc);
    }
    for j in 1..8 {
        q[j] ^= d[j - 1];
    }
    for j in [0, 1, 3, 4] {
        q[j] ^= d[7];
    }
}

pub struct Aes {
    keys: [Planes; 15],
    rounds: usize,
}
impl Aes {
    pub fn new(key: &[u8]) -> Option<Self> {
        if key.len() != 16 && key.len() != 32 {
            return None;
        }
        let n = key.len() / 4;
        let rounds = n + 6;
        let mut expanded = [0u8; 240];
        expanded[..key.len()].copy_from_slice(key);
        let mut rc = 1u8;
        for i in n..4 * (rounds + 1) {
            let mut w = [0; 4];
            w.copy_from_slice(&expanded[4 * i - 4..4 * i]);
            if i % n == 0 || (n == 8 && i % n == 4) {
                w.copy_from_slice(&bytes(sub(planes(&expanded[4 * i - 4..4 * i])))[..4]);
                if i % n == 0 {
                    w = [w[1] ^ rc, w[2], w[3], w[0]];
                    rc = (rc << 1) ^ (0x1b & 0u8.wrapping_sub(rc >> 7));
                }
            }
            for j in 0..4 {
                expanded[i * 4 + j] = expanded[(i - n) * 4 + j] ^ w[j];
            }
        }
        let mut keys = [[0; 8]; 15];
        for i in 0..=rounds {
            keys[i] = planes(&expanded[i * 16..i * 16 + 16]);
        }
        expanded.fill(0);
        std::hint::black_box(&expanded);
        Some(Self { keys, rounds })
    }

    pub fn block(&self, x: [u8; 16]) -> [u8; 16] {
        let mut q = planes(&x);
        for j in 0..8 {
            q[j] ^= self.keys[0][j];
        }
        for i in 1..=self.rounds {
            q = sub(q);
            for j in 0..8 {
                let a = q[j];
                q[j] = (a & 0x1111)
                    | (a.rotate_right(4) & 0x2222)
                    | (a.rotate_right(8) & 0x4444)
                    | (a.rotate_right(12) & 0x8888);
            }
            if i != self.rounds {
                mix(&mut q);
            }
            for j in 0..8 {
                q[j] ^= self.keys[i][j];
            }
        }
        bytes(q)
    }

    pub fn ctr(&self, iv: [u8; 16], data: &mut [u8]) {
        self.ctr_masked(iv, data, true)
    }

    pub(crate) fn ctr_masked(&self, iv: [u8; 16], data: &mut [u8], apply: bool) {
        let mask = 0u8.wrapping_sub(apply as u8);
        let mut count = u128::from_be_bytes(iv);
        for chunk in data.chunks_mut(16) {
            let mut pad = self.block(count.to_be_bytes());
            for i in 0..chunk.len() {
                chunk[i] ^= pad[i] & mask;
            }
            pad.fill(0);
            std::hint::black_box(&pad);
            count = count.wrapping_add(1);
        }
    }
}

// GHASH in the wire bit order. The first bit represents 1.
fn step(x: u128) -> u128 {
    (x >> 1) ^ ((0xe1 << 120) & 0u128.wrapping_sub(x & 1))
}
fn product(x: u128, mut y: u128) -> u128 {
    let mut z = 0;
    for i in 0..128 {
        z ^= y & 0u128.wrapping_sub((x >> (127 - i)) & 1);
        y = step(y);
    }
    z
}

// Expand GHASH as C1 H^(m+1) xor ... xor Cm H^2 xor lengths H.
// Index only by public ciphertext/length nibbles, never a GHASH state.
pub struct Gcm {
    aes: Aes,
    h: u128,
    powers: Vec<[[u128; 16]; 32]>,
}
impl Gcm {
    pub fn new(key: &[u8; 32]) -> Self {
        let aes = Aes::new(key).unwrap();
        let h = u128::from_be_bytes(aes.block([0; 16]));
        let mut powers = Vec::with_capacity(11);
        let mut p = h;
        for _ in 0..11 {
            let mut table = [[0; 16]; 32];
            let mut v = p;
            for i in 0..32 {
                for bit in [8, 4, 2, 1] {
                    for j in (0..16).step_by(2 * bit) {
                        table[i][bit + j] = table[i][j] ^ v;
                    }
                    v = step(v);
                }
            }
            powers.push(table);
            p = product(p, h);
        }
        Self { aes, h, powers }
    }
    fn hash(&self, c: &[u8]) -> u128 {
        let size = (c.len() as u64).wrapping_mul(8);
        let blocks = c.len().div_ceil(16);
        if blocks >= self.powers.len() {
            let mut z = 0;
            for chunk in c.chunks(16) {
                let mut b = [0; 16];
                b[..chunk.len()].copy_from_slice(chunk);
                z = product(z ^ u128::from_be_bytes(b), self.h);
            }
            return product(z ^ (size as u128), self.h);
        }
        let mut z = 0;
        for i in 0..16 {
            z ^= self.powers[0][31 - i][((size >> (i * 4)) & 15) as usize];
        }
        for (i, chunk) in c.chunks(16).enumerate() {
            let table = &self.powers[blocks - i];
            for j in 0..chunk.len() {
                z ^= table[j * 2][(chunk[j] >> 4) as usize]
                    ^ table[j * 2 + 1][(chunk[j] & 15) as usize];
            }
        }
        z
    }
    /// 96-bit IV, no AAD. Leave ciphertext unchanged on failure.
    pub fn open(&self, iv: [u8; 12], tag: [u8; 16], data: &mut [u8]) -> bool {
        if data.len().div_ceil(16) > 0xffff_fffe {
            return false;
        }
        let valid = self.authentic(iv, tag, data);
        let mut ctr = [0; 16];
        ctr[..12].copy_from_slice(&iv);
        ctr[15] = 2;
        self.aes.ctr_masked(ctr, data, valid);
        valid
    }
    pub fn authentic(&self, iv: [u8; 12], tag: [u8; 16], data: &[u8]) -> bool {
        if data.len().div_ceil(16) > 0xffff_fffe {
            return false;
        }
        let mut ctr = [0; 16];
        ctr[..12].copy_from_slice(&iv);
        ctr[15] = 1;
        let expected = self.hash(data) ^ u128::from_be_bytes(self.aes.block(ctr));
        expected ^ u128::from_be_bytes(tag) == 0
    }
}

impl Drop for Aes {
    fn drop(&mut self) {
        self.keys.fill([0; 8]);
        std::hint::black_box(&self.keys);
    }
}
impl Drop for Gcm {
    fn drop(&mut self) {
        self.h = 0;
        self.powers.fill([[0; 16]; 32]);
        std::hint::black_box((&self.h, &self.powers));
    }
}
