// Only the synthetic test workload. This driver has no filesystem inputs.
use std::io::{Read, Write};
use wisp_groth16::{
    fq::Fq,
    fr::Fr,
    g1::{G1, G1Affine},
    g2::{Fq2, G2, G2Affine},
    ntt::odd_coset,
    prove::{self, Queries, Window},
    wtns, zkey,
};

struct State {
    params: zkey::ZKey,
    witness: Vec<Fr>,
}

fn number(b: &[u8]) -> usize {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize
}

#[inline(never)]
fn prepare(io: &[u8]) -> State {
    let end = 4 + number(io);
    State {
        params: zkey::parse(&io[4..end]).unwrap(),
        witness: wtns::parse(&io[end..]).unwrap(),
    }
}

const RECORD: usize = 193;
fn encode(p: Window, b: &mut [u8]) {
    let fields = match p {
        Window::Base(a) => {
            b[0] = 1;
            [a.x, a.y, a.z, Fq::ZERO, Fq::ZERO, Fq::ZERO]
        }
        Window::Extension(a) => {
            b[0] = 2;
            [a.x.0, a.x.1, a.y.0, a.y.1, a.z.0, a.z.1]
        }
    };
    for j in 0..6 {
        b[1 + j * 32..33 + j * 32].copy_from_slice(&fields[j].to_montgomery());
    }
}
fn decode(b: &[u8]) -> Window {
    let mut f = [Fq::ZERO; 6];
    for j in 0..6 {
        f[j] = Fq::from_montgomery(&b[1 + j * 32..33 + j * 32]).unwrap();
    }
    if b[0] == 1 {
        Window::Base(G1 {
            x: f[0],
            y: f[1],
            z: f[2],
        })
    } else {
        assert!(b[0] == 2);
        Window::Extension(G2 {
            x: Fq2(f[0], f[1]),
            y: Fq2(f[2], f[3]),
            z: Fq2(f[4], f[5]),
        })
    }
}

// [command, id, stride, reserved] then in/out bytes. Return length in bytes.
#[inline(never)]
fn entry(io: &mut [u8], state: &State) -> usize {
    let key = &state.params;
    let w = &state.witness;
    let n = key.domain_size();
    let cmd = io[0];
    let id = io[1] as usize;
    let stride = io[2] as usize;
    let data = &mut io[4..];
    if cmd == 1 {
        let mut abc = prove::evaluations(key, w).unwrap();
        odd_coset(&mut abc[id]).unwrap();
        for j in 0..n {
            data[32 * j..32 * j + 32].copy_from_slice(&abc[id][j].to_montgomery());
        }
        return n * 32;
    }
    if cmd == 2 {
        let mut abc = [
            Vec::with_capacity(n),
            Vec::with_capacity(n),
            Vec::with_capacity(n),
        ];
        for i in 0..3 {
            for j in 0..n {
                let off = (i * n + j) * 32;
                abc[i].push(Fr::from_montgomery(&data[off..off + 32]).unwrap());
            }
        }
        let h = prove::h_scalars(&abc).unwrap();
        for j in 0..n {
            for k in 0..4 {
                let off = 32 * j + 8 * k;
                data[off..off + 8].copy_from_slice(&h[j][k].to_le_bytes());
            }
        }
        return n * 32;
    }
    let mut h = Vec::with_capacity(n);
    for j in 0..n {
        let mut scalar = [0u64; 4];
        for k in 0..4 {
            let off = 32 * j + 8 * k;
            scalar[k] = number(&data[off..]) as u64 | ((number(&data[off + 4..]) as u64) << 32);
        }
        h.push(scalar);
    }
    let k = prove::scalars(w);
    let q = Queries::new(key, &k, &h).unwrap();
    if cmd == 3 {
        assert!(id < stride);
        let mut i = id;
        let mut pos = 0;
        while i < q.count() {
            encode(q.run(i), &mut data[pos..pos + RECORD]);
            pos += RECORD;
            i += stride;
        }
        return pos;
    }
    assert!(cmd == 4);
    let mut parts = Vec::with_capacity(q.count());
    assert!(data.len() == n * 32 + q.count() * RECORD);
    for i in 0..q.count() {
        let pos = n * 32 + i * RECORD;
        parts.push(decode(&data[pos..pos + RECORD]));
    }
    let p = q
        .finish(
            key,
            w,
            Fr::from_u64(123456789),
            -Fr::from_u64(987654321),
            &parts,
        )
        .unwrap();
    assert!(!p.a.is_identity() && !p.b.is_identity() && !p.c.is_identity());
    let fields = [
        p.a.x, p.a.y, p.b.x.0, p.b.x.1, p.b.y.0, p.b.y.1, p.c.x, p.c.y,
    ];
    for i in 0..8 {
        data[32 * i..32 * i + 32].copy_from_slice(&fields[i].to_le_bytes());
    }
    for i in 0..p.public_signals.len() {
        data[256 + 32 * i..288 + 32 * i].copy_from_slice(&p.public_signals[i].to_le_bytes());
    }
    256 + p.public_signals.len() * 32
}

// Two canonical operands, G2 generator, then independent random choices.
// Walk both curves and emit all Jacobian coordinates after each operation.
#[inline(never)]
fn fuzz(io: &mut [u8]) {
    let base = G1Affine {
        x: Fq::ONE,
        y: Fq::from_u64(2),
    };
    let ext = G2Affine {
        x: Fq2(
            Fq::from_le_bytes(&io[0..32]).unwrap(),
            Fq::from_le_bytes(&io[32..64]).unwrap(),
        ),
        y: Fq2(
            Fq::from_le_bytes(&io[64..96]).unwrap(),
            Fq::from_le_bytes(&io[96..128]).unwrap(),
        ),
    };
    let mut p = G1::identity();
    let mut q = G2::identity();
    let mut i = 128;
    while i < io.len() {
        let data = &mut io[i..i + 352];
        let x = Fr::from_le_bytes(&data[..32]).unwrap();
        let y = Fr::from_le_bytes(&data[32..64]).unwrap();
        let a = Fq::from_le_bytes(&data[..32]).unwrap();
        let b = Fq::from_le_bytes(&data[32..64]).unwrap();
        let u = match data[64] & 3 {
            0 => x + y,
            1 => x - y,
            2 => x * y,
            _ => x.square(),
        };
        let v = match data[65] & 3 {
            0 => a + b,
            1 => a - b,
            2 => a * b,
            _ => a.square(),
        };
        p = match data[66] & 3 {
            0 => p.double(),
            1 => p.add_mixed(base),
            2 => p + base.jacobian(),
            _ => p + p,
        };
        q = match data[67] & 3 {
            0 => q.double(),
            1 => q.add_mixed(ext),
            2 => q + ext.jacobian(),
            _ => q + q,
        };
        data[..32].copy_from_slice(&u.to_le_bytes());
        let fields = [v, p.x, p.y, p.z, q.x.0, q.x.1, q.y.0, q.y.1, q.z.0, q.z.1];
        for j in 0..10 {
            data[32 + j * 32..64 + j * 32].copy_from_slice(&fields[j].to_le_bytes());
        }
        i += 352;
    }
}

fn main() {
    let mut input = Vec::new();
    std::io::stdin().read_to_end(&mut input).unwrap();
    if input[0] == 0 {
        fuzz(&mut input[1..]);
        std::io::stdout().write_all(&input[1..]).unwrap();
        return;
    }
    let state = prepare(&input[1..]);
    let size = 32 * state.params.domain_size();
    let mut io = vec![0; 4 + 3 * size];
    for j in (0..3).rev() {
        io[0] = 1;
        io[1] = j as u8;
        assert!(entry(&mut io, &state) == size);
        if j != 0 {
            let bytes = io[4..4 + size].to_vec();
            io[4 + j * size..4 + (j + 1) * size].copy_from_slice(&bytes);
        }
    }
    io[0] = 2;
    assert!(entry(&mut io, &state) == size);
    let mut finish = io[..4 + size].to_vec();
    io[0] = 3;
    io[2] = 1;
    let len = entry(&mut io, &state);
    finish.extend_from_slice(&io[4..4 + len]);
    finish[0] = 4;
    let n = entry(&mut finish, &state);
    std::io::stdout().write_all(&finish[4..4 + n]).unwrap();
}
