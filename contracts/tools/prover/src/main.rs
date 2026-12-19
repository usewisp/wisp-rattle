use std::io::Write;
use std::process::{Command, Stdio};
use wisp_groth16::{
    fq::Fq,
    fr::Fr,
    g1::{G1, G1Affine},
    msm, ntt,
};

struct Samples(u64);

impl Samples {
    fn bytes(&mut self) -> [u8; 32] {
        let mut b = [0u8; 32];
        for chunk in b.chunks_exact_mut(8) {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            chunk.copy_from_slice(&self.0.to_le_bytes());
        }
        b
    }

    fn fr(&mut self) -> Fr {
        loop {
            let mut bytes = self.bytes();
            bytes[31] &= 63;
            if let Some(x) = Fr::from_le_bytes(&bytes) {
                return x;
            }
        }
    }

    fn fq(&mut self) -> Fq {
        loop {
            let mut bytes = self.bytes();
            bytes[31] &= 63;
            if let Some(x) = Fq::from_le_bytes(&bytes) {
                return x;
            }
        }
    }

    fn point(&mut self) -> G1 {
        G1Affine {
            x: Fq::ONE,
            y: Fq::from_u64(2),
        }
        .scale(self.fr())
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("path to compare binary");
    let count: u32 = args.next().map(|s| s.parse().unwrap()).unwrap_or(1024);
    let mut rng = Samples(0x724d_489f_ff81_526d);
    let mut input = count.to_le_bytes().to_vec();
    let mut expected = Vec::new();
    for i in 0..count {
        let x = rng.fq();
        let y = rng.fq();
        let bytes = rng.bytes();
        input.extend(x.to_le_bytes());
        input.extend(y.to_le_bytes());
        input.extend(bytes);
        let reduced = bytes.iter().fold(Fq::ZERO, |a, &b| {
            a * Fq::from_u64(256) + Fq::from_u64(b as u64)
        });
        for v in [
            x + y,
            x - y,
            -x,
            x * y,
            x.square(),
            x.inverse().unwrap_or(Fq::ZERO),
            reduced,
        ] {
            expected.push(v.to_le_bytes());
        }
        let mut p = rng.point();
        let mut q = rng.point();
        match i % 16 {
            0 => p = G1::identity(),
            1 => q = G1::identity(),
            2 => q = p.to_affine().jacobian(),
            3 => q = G1 { y: -p.y, ..p },
            _ => (),
        }
        for v in [p, q] {
            for c in [v.x, v.y, v.z] {
                input.extend(c.to_le_bytes());
            }
        }
        let a = p.to_affine();
        let b = q.to_affine();
        let m = rng.fr();
        let n = rng.fr();
        input.extend(m.to_le_bytes());
        input.extend(n.to_le_bytes());
        let sum = msm::msm(&[a, b], &[m.limbs(), n.limbs()]).unwrap();
        assert_eq!(sum.to_affine(), (a.scale(m) + b.scale(n)).to_affine());
        for v in [p, q, p.double(), p + q, p.add_mixed(b), a.scale(m), sum] {
            let pt = v.to_affine();
            expected.push(pt.x.to_le_bytes());
            expected.push(pt.y.to_le_bytes());
        }
        let v: [Fr; 16] = std::array::from_fn(|_| rng.fr());
        for x in v {
            input.extend(x.to_le_bytes());
        }
        let t = v[1] * v[2];
        expected.push((v[0] + t).to_le_bytes());
        expected.push((v[0] - t).to_le_bytes());
        for len in [2, 4, 8, 16] {
            let mut fft = v[..len].to_vec();
            ntt::fft(&mut fft, false).unwrap();
            for x in fft {
                expected.push(x.to_le_bytes());
            }
        }
    }
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || pipe.write_all(&input));
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "Rattle exit {}", out.status);
    writer.join().unwrap().unwrap();
    assert_eq!(expected.len(), count as usize * 53);
    assert_eq!(out.stdout.len(), expected.len() * 32);
    for (i, (a, b)) in expected.iter().zip(out.stdout.chunks_exact(32)).enumerate() {
        assert_eq!(a, b, "case {}, field {}", i / 53, i % 53);
    }
    println!(
        "{count} cases matched for Fq, G1, scalar_mul, two-term MSM, butterfly and FFT 2/4/8/16 (53 full field values per case)"
    );
}
