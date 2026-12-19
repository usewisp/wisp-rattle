// Compile the sibling modules in this test crate so wrappers can also
// call private line and digit functions without modifying either sibling.
#![allow(dead_code)]
#[macro_use]
#[path = "../../../verify/src/field.rs"]
mod field;
#[path = "../../../verify/src/constants.rs"]
mod constants;
#[path = "../../../verify/src/fq.rs"]
mod fq;
#[path = "../../../verify/src/fr.rs"]
mod fr;
#[path = "../../../verify/src/g1.rs"]
mod g1;
#[path = "../../../verify/src/g2.rs"]
mod g2;
#[path = "../../../verify/src/tower.rs"]
mod tower;
mod pairing {
    include!("../../../verify/src/pairing.rs");
    use super::tower::Fq6;
    pub fn compare(t: G2, q: G2Affine, x: Fq12, p: G1Affine) -> (G2, Fq6, G2, Fq6, Fq12, Fq12) {
        let mut d = t;
        let mut s = t;
        let Line(a, b, c) = tangent(&mut d);
        let Line(e, f, g) = chord(&mut s, q);
        (
            d,
            Fq6(a, b, c),
            s,
            Fq6(e, f, g),
            Fq12::ONE.line(a.scale(p.y), b.scale(p.x), c),
            step(x, &[(p, &Lines(vec![Line(e, f, g)]))], 0),
        )
    }
}
mod digits {
    // The included implementation imports crate::g1. Its coordinate
    // parameter is generic, and the extraction code only reads scalars.
    include!("../../../groth16/src/msm.rs");
    pub fn check(bytes: [u8; 32], out: &mut Vec<u8>) {
        let n = std::array::from_fn(|j| {
            u64::from_le_bytes(bytes[j * 8..j * 8 + 8].try_into().unwrap())
        });
        let p = crate::g1::G1Affine {
            x: crate::fq::Fq::ONE,
            y: crate::fq::Fq::from_u64(2),
        };
        for width in 1..=13 {
            let plan = Msm {
                bases: &[p],
                scalars: &[n],
                active: vec![0],
                ones: Jacobian::identity(),
                width,
            };
            for bit in (0..=256).step_by(width) {
                let (d, neg) = plan.signed(0, bit);
                let raw = if bit == 256 { 0 } else { digit(n, bit, width) };
                let word = (d as u32) + ((neg as u32) << 15) + ((raw as u32) << 16);
                out.extend(word.to_le_bytes());
            }
        }
    }
}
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

use crate::g1::Coordinate;
use crate::g2::{Fq2 as E, G2 as T};
use crate::tower::{Fq6 as S, Fq12 as D};
fn put2(out: &mut Vec<u8>, x: E) {
    out.extend(x.0.to_le_bytes());
    out.extend(x.1.to_le_bytes());
}
fn put6(out: &mut Vec<u8>, x: S) {
    for a in [x.0, x.1, x.2] {
        put2(out, a);
    }
}
fn put12(out: &mut Vec<u8>, x: D) {
    put6(out, x.0);
    put6(out, x.1);
}
fn xyz(out: &mut Vec<u8>, t: T) {
    for a in [t.x, t.y, t.z] {
        put2(out, a);
    }
}
fn extension(rng: &mut Samples, input: &mut Vec<u8>, out: &mut Vec<u8>, i: u32) {
    let mut random = || fq::Fq::from_le_bytes(&rng.fq().to_le_bytes()).unwrap();
    let mut ext = || E(random(), random());
    let mut six = || S(ext(), ext(), ext());
    let x = D(six(), six());
    let y = D(six(), six());
    put12(input, x);
    put12(input, y);
    let a = x.0.0;
    let b = y.0.0;
    for n in [a + b, a - b, a * b, a.square()] {
        put2(out, n);
    }
    put6(out, x.0 * y.0);
    put6(out, x.0.square());
    put12(out, x * y);
    put12(out, x.square());
    let mut t = T {
        x: ext(),
        y: ext(),
        z: ext(),
    };
    let mut u = T {
        x: ext(),
        y: ext(),
        z: ext(),
    };
    let q = g2::G2Affine { x: ext(), y: ext() };
    let p = g1::G1Affine {
        x: random(),
        y: random(),
    };
    match i % 16 {
        0 => t = T::identity(),
        1 => u = T::identity(),
        2 => u = t,
        3 => u = T { y: -t.y, ..t },
        4 => t.y = E::ZERO,
        _ => (),
    }
    xyz(input, t);
    xyz(input, u);
    put2(input, q.x);
    put2(input, q.y);
    input.extend(p.x.to_le_bytes());
    input.extend(p.y.to_le_bytes());
    xyz(out, t.double());
    xyz(out, t + u);
    let (d, l, s, m, f, g) = pairing::compare(t, q, x, p);
    xyz(out, d);
    put6(out, l);
    xyz(out, s);
    put6(out, m);
    put12(out, f);
    put12(out, g);
}

fn equation(rng: &mut Samples, input: &mut Vec<u8>, out: &mut Vec<u8>, g: G2Affine) {
    let l: [Fr; 4] = std::array::from_fn(|_| rng.fr());
    let r: [Fr; 4] = std::array::from_fn(|_| rng.fr());
    let v = Fr::from_u64(u16::from_le_bytes(rng.bytes()[..2].try_into().unwrap()) as u64);
    for x in l.into_iter().chain(r).chain([v]) {
        input.extend(x.to_le_bytes());
    }
    let a = rng.point().to_affine();
    let b = rng.point().to_affine();
    let q = g.scale(rng.fr()).to_affine();
    for x in [
        a.x, a.y, b.x, b.y, q.x.0, q.x.1, q.y.0, q.y.1, g.x.0, g.x.1, g.y.0, g.y.1,
    ] {
        input.extend(x.to_le_bytes());
    }
    let u = rng.fr();
    let s = rng.fr();
    input.extend(u.to_le_bytes());
    input.extend(s.to_le_bytes());
    let rows = |m: [Fr; 4]| vec![m[0] + m[1] * v, m[2] + m[3] * v];
    let left = rows(l);
    let right = rows(r);
    let c = left.iter().zip(&right).map(|(&a, &b)| a * b).collect();
    let mut evals = [left, right, c];
    for z in &mut evals {
        ntt::odd_coset(z).unwrap();
    }
    let h = wisp_groth16::prove::h_scalars(&evals).unwrap();
    let k = [Fr::ONE.limbs(), v.limbs()];
    let pa = msm::msm(&[a, b], &k).unwrap().add_mixed(b) + a.scale(u);
    let b1 = msm::msm(&[b, a], &k).unwrap().add_mixed(a) + a.scale(s);
    let pb = (msm::msm(&[q, g], &k).unwrap().add_mixed(g) + q.scale(s)).to_affine();
    let (pa, b1) = pa.affine_pair(b1);
    let pc = (msm::msm(&[b], &k[1..]).unwrap()
        + msm::msm(&[a, b], &h).unwrap()
        + pa.scale(s)
        + b1.scale(u)
        + a.scale(-(u * s)))
    .to_affine();
    for x in [pa.x, pa.y, pb.x.0, pb.x.1, pb.y.0, pb.y.1, pc.x, pc.y] {
        out.extend(x.to_le_bytes());
    }
}

fn pair_case(rng: &mut Samples, input: &mut Vec<u8>, out: &mut Vec<u8>, i: u32, g: G2Affine) {
    let fq = |x: Fq| fq::Fq::from_le_bytes(&x.to_le_bytes()).unwrap();
    for j in 0..16 {
        let x = if i == 0 || (i % 3 == 0 && j % 5 == 0) {
            E::ZERO
        } else {
            E(fq(rng.fq()), fq(rng.fq()))
        };
        put2(input, x);
        put2(out, x.inverse().unwrap_or(E::ZERO));
    }
    let a = if i % 64 == 0 {
        G1Affine::identity()
    } else {
        rng.point().to_affine()
    };
    let b = g.scale(rng.fr()).to_affine();
    let p = g1::G1Affine {
        x: fq(a.x),
        y: fq(a.y),
    };
    let q = g2::G2Affine {
        x: E(fq(b.x.0), fq(b.x.1)),
        y: E(fq(b.y.0), fq(b.y.1)),
    };
    for n in [p.x, p.y, q.x.0, q.x.1, q.y.0, q.y.1] {
        input.extend(n.to_le_bytes());
    }
    let f = pairing::miller(&[(p, &pairing::Lines::new(q))]);
    put12(out, f);
    let reduced = f.final_exponentiation().unwrap();
    put12(out, reduced);
    if !p.is_identity() {
        use wisp_verify::{
            g1::G1Affine as P,
            g2::{Fq2 as B, G2Affine as Q},
        };
        let cv = |x: fq::Fq| wisp_verify::fq::Fq::from_le_bytes(&x.to_le_bytes()).unwrap();
        let ce = |x: E| B(cv(x.0), cv(x.1));
        let actual = wisp_verify::pairing::pairing(
            P {
                x: cv(p.x),
                y: cv(p.y),
            },
            Q {
                x: ce(q.x),
                y: ce(q.y),
            },
        )
        .unwrap();
        let mut expected = Vec::new();
        for s in [actual.0, actual.1] {
            for e in [s.0, s.1, s.2] {
                expected.extend(e.0.to_le_bytes());
                expected.extend(e.1.to_le_bytes());
            }
        }
        assert_eq!(expected, &out[out.len() - 384..]);
    }
}

fn bucket_case(rng: &mut Samples, input: &mut Vec<u8>, out: &mut Vec<u8>) {
    let a = rng.point().to_affine();
    let b = rng.point().to_affine();
    for x in [a.x, a.y, b.x, b.y] {
        input.extend(x.to_le_bytes());
    }
    let mut bases = Vec::with_capacity(4096);
    let mut scalars = Vec::with_capacity(4096);
    let mut choices = [0u8; 4096];
    for chunk in choices.chunks_mut(32) {
        chunk.copy_from_slice(&rng.bytes());
    }
    // Pushing reverses each list. All eight rounds keep 512 live
    // buckets. A nonzero upper word prevents the special scalar-one path.
    for row in choices.chunks_mut(512).rev() {
        for (i, choice) in row.iter_mut().enumerate() {
            let d = i + 1;
            if d == 512 {
                *choice |= 2;
            }
            bases.push(if *choice & 1 == 0 { a } else { b });
            let raw = if *choice & 2 != 0 { 1024 - d } else { d };
            scalars.push([raw as u64, 1, 0, 0]);
        }
    }
    input.extend(choices);
    let plan = msm::Msm::new(&bases, &scalars).unwrap();
    assert_eq!(plan.windows(), 26);
    let window = plan.window_sum(0).to_affine();
    out.extend(window.x.to_le_bytes());
    out.extend(window.y.to_le_bytes());
}

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().unwrap();
    let count: u32 = args.next().map(|s| s.parse().unwrap()).unwrap_or(1024);
    let mode = args.next();
    let pairing = mode.as_deref() == Some("pair");
    let buckets = mode.as_deref() == Some("buckets");
    assert!(mode.is_none() || pairing || buckets);
    assert!(count > 0);
    let mut input = count.to_le_bytes().to_vec();
    let mut out = Vec::new();
    let mut rng = Samples(0xad15_5cd3_f013_28c9);
    let g = generator();
    for i in 0..count {
        if buckets {
            bucket_case(&mut rng, &mut input, &mut out);
            continue;
        }
        if pairing {
            pair_case(&mut rng, &mut input, &mut out, i, g);
            continue;
        }
        for j in 0..128 {
            let x = if i == 0 || (i % 3 == 0 && j % 5 == 0) {
                Fq::ZERO
            } else {
                rng.fq()
            };
            input.extend(x.to_le_bytes());
            out.extend(x.inverse().unwrap_or(Fq::ZERO).to_le_bytes());
        }
        let n = match i {
            0 => [0; 32],
            1 => [255; 32],
            _ => rng.bytes(),
        };
        input.extend(n);
        digits::check(n, &mut out);
        let mut f: [Fr; 16] = std::array::from_fn(|_| rng.fr());
        let mut b = f;
        for x in f {
            input.extend(x.to_le_bytes());
        }
        ntt::fft(&mut f, false).unwrap();
        ntt::fft(&mut b, true).unwrap();
        for j in 0..16 {
            out.extend(f[j].to_le_bytes());
            out.extend(b[j].to_le_bytes());
        }
        equation(&mut rng, &mut input, &mut out, g);
        extension(&mut rng, &mut input, &mut out, i);
    }
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || pipe.write_all(&input));
    let got = child.wait_with_output().unwrap();
    assert!(got.status.success(), "child exit {}", got.status);
    writer.join().unwrap().unwrap();
    assert_eq!(got.stdout.len(), out.len());
    let size = out.len() / count as usize;
    for (j, (&x, &y)) in out.iter().zip(&got.stdout).enumerate() {
        assert_eq!(x, y, "case {} offset {}", j / size, j % size);
    }
    if buckets {
        println!(
            "{count} cases matched, 4096 active G1 inputs, 512 buckets, eight batch rounds, first width-10 window"
        );
        return;
    }
    if pairing {
        println!(
            "{count} cases matched, {size} bytes each: Fq2 batch 16, single-term Miller loop and final exponentiation"
        );
        return;
    }
    println!(
        "{count} cases matched, {size} bytes each: batch 128, raw and signed digits widths 1..13, FFT/IFFT 16, witness to A/B/C, Fq2/6/12, G2, tangent/chord and evaluated lines"
    );
}
