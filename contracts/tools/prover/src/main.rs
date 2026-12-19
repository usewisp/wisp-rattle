use std::io::Write;
use std::process::{Command, Stdio};
use wisp_groth16::{
    fq::Fq,
    fr::Fr,
    g1::{G1, G1Affine},
    g2::{Fq2, G2Affine},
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

// Public BN254 twist generator. Check the equation in component order.
fn generator() -> G2Affine {
    fn number(s: &str) -> Fq {
        s.bytes().fold(Fq::ZERO, |a, b| {
            a * Fq::from_u64(10) + Fq::from_u64((b - b'0') as u64)
        })
    }
    let x = Fq2(
        number("10857046999023057135944570762232829481370756359578518086990519993285655852781"),
        number("11559732032986387107991004021392285783925812861821192530917403151452391805634"),
    );
    let y = Fq2(
        number("8495653923123431417604973247489272438418190587263600148770280649306958101930"),
        number("4082367875863433681332203403145435568316851327593401208105741076214120093531"),
    );
    assert_eq!(
        (y * y - x * x * x) * Fq2(Fq::from_u64(9), Fq::ONE),
        Fq2(Fq::from_u64(3), Fq::ZERO)
    );
    G2Affine { x, y }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("path to compare binary");
    let count: u32 = args.next().map(|s| s.parse().unwrap()).unwrap_or(1024);
    let mut rng = Samples(0x724d_489f_ff81_526d);
    let mut input = count.to_le_bytes().to_vec();
    let mut expected = Vec::new();
    let beta = generator();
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
        for v in [p, q, p.double(), p + q, p.add_mixed(b)] {
            let pt = v.to_affine();
            expected.push(pt.x.to_le_bytes());
            expected.push(pt.y.to_le_bytes());
        }
        for v in [p.double(), p.add_mixed(b), p + q] {
            let pt = v.to_affine();
            for coord in [v.x, v.y, v.z, pt.x, pt.y] {
                expected.push(coord.to_le_bytes());
            }
        }
        for v in [a.scale(m), sum] {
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
        let mut coeff = v;
        ntt::fft(&mut coeff, true).unwrap();
        let mut odd = v;
        ntt::odd_coset(&mut odd).unwrap();
        for x in coeff.into_iter().chain(odd) {
            expected.push(x.to_le_bytes());
        }
        let qt = beta.scale(rng.fr()).to_affine();
        let delta = qt.jacobian().double().to_affine();
        for g in [qt, beta, delta] {
            for c in [g.x.0, g.x.1, g.y.0, g.y.1] {
                input.extend(c.to_le_bytes());
            }
        }
        let mut sample =
            || Fr::from_u64(u16::from_le_bytes(rng.bytes()[..2].try_into().unwrap()) as u64);
        let wtn = sample();
        let private = sample();
        let h = sample();
        for v in [wtn, private, h] {
            input.extend(v.to_le_bytes());
        }
        let query = |p, k: Fr| msm::msm(&[p], &[k.limbs()]).unwrap();
        let pa = query(a, wtn).add_mixed(b) + a.scale(m);
        let b1 = query(b, wtn).add_mixed(a) + a.scale(n);
        let pb =
            (msm::msm(&[qt], &[wtn.limbs()]).unwrap().add_mixed(beta) + delta.scale(n)).to_affine();
        let (pa, b1) = pa.affine_pair(b1);
        let pc = (query(b, private) + query(a, h) + pa.scale(n) + b1.scale(m) + a.scale(-(m * n)))
            .to_affine();
        for c in [pa.x, pa.y, pb.x.0, pb.x.1, pb.y.0, pb.y.1, pc.x, pc.y] {
            expected.push(c.to_le_bytes());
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
    assert_eq!(expected.len(), count as usize * 108);
    assert_eq!(out.stdout.len(), expected.len() * 32);
    for (i, (a, b)) in expected.iter().zip(out.stdout.chunks_exact(32)).enumerate() {
        assert_eq!(a, b, "case {}, field {}", i / 108, i % 108);
    }
    println!(
        "{count} cases matched for Fq, G1, scalar_mul, two-term MSM, butterfly, FFT 2/4/8/16, raw and normalized Jacobian double/mixed/add, IFFT and odd coset 16, reference A/B/C (108 full field values per case)"
    );
}
