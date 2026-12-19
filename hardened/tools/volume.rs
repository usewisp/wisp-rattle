mod fixture;
use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
use wisp_groth16::{
    fq::Fq,
    fr::Fr,
    g1::{Affine, Coordinate, Jacobian},
    g2::Fq2,
    msm::msm,
    ntt::fft,
    wtns, zkey,
};
use wisp_poseidon::{Fr as P, poseidon};
use wisp_scan::Scanner;

const SEED: u64 = 724539;
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn scalar(&mut self) -> Fr {
        let mut bytes = [0; 32];
        for chunk in bytes.chunks_exact_mut(8) {
            chunk.copy_from_slice(&self.next().to_le_bytes());
        }
        bytes[31] &= 31;
        Fr::from_le_bytes(&bytes).unwrap()
    }
}

fn field(rows: &[u8], rng: &mut Rng, i: usize) {
    macro_rules! check {
        ($ty:ty,$offset:expr) => {
            let row = &rows[(i % 8192) * 448 + $offset..];
            let read = |j: usize| <$ty>::from_le_bytes(&row[32 * j..32 * j + 32]).unwrap();
            let (x, y) = (read(0), read(1));
            assert_eq!(
                [x + y, x - y, x * y, x.square(), x.inverse_or_zero()],
                [read(2), read(3), read(4), read(5), read(6)]
            );
            let z = <$ty>::from_u64(rng.next());
            assert_eq!((x + y) * z, x * z + y * z);
            assert_eq!(x * y * z, x * (y * z));
            assert_eq!((x + z) - z, x);
            let mut a = x;
            let mut b = y;
            <$ty>::conditional_swap(&mut a, &mut b, true);
            assert_eq!((a, b), (y, x));
        };
    }
    check!(Fr, 0);
    check!(Fq, 224);
    let row = &rows[(i % 8192) * 448..];
    let read = |j: usize| P::from_le_bytes(row[32 * j..32 * j + 32].try_into().unwrap()).unwrap();
    let (x, y) = (read(0), read(1));
    assert_eq!(
        [x + y, x - y, x * y, x.square(), x.inverse_or_zero()],
        [read(2), read(3), read(4), read(5), read(6)]
    );
    assert_eq!(
        P::from_decimal(std::str::from_utf8(&x.decimal_fixed()).unwrap()),
        Some(x)
    );
}
fn curve<F: Coordinate + std::fmt::Debug>(g: Affine<F>, rng: &mut Rng) {
    let (a, b, c) = (rng.scalar(), rng.scalar(), rng.scalar());
    let (p, q, r) = (g.scale(a), g.scale(b), g.scale(c));
    let constant = g.y.square() - g.x.square() * g.x;
    for t in [p, q, r, p + q, p.double(), p + q + r] {
        let x = t.to_affine();
        assert!(x.is_identity() || x.y.square() == x.x.square() * x.x + constant);
    }
    assert_eq!(((p + q) + r).to_affine(), (p + (q + r)).to_affine());
    assert_eq!(p.double().to_affine(), (p + p).to_affine());
    assert_eq!((p + q).to_affine(), g.scale(a + b).to_affine());
}
fn multi<F: Coordinate + std::fmt::Debug>(g: Affine<F>, rng: &mut Rng, mode: usize) {
    let mut points = vec![];
    let mut scalars = vec![];
    let mut expected = Jacobian::identity();
    let n = if mode == 5 {
        1
    } else {
        2 + (rng.next() % 8) as usize
    };
    let mut next = g.jacobian();
    for j in 0..n {
        let p = match mode {
            3 => g,
            4 => Affine::identity(),
            _ => next.to_affine(),
        };
        let k = match mode {
            0 => Fr::ZERO,
            1 => Fr::ONE,
            2 => -Fr::ONE,
            _ => rng.scalar(),
        };
        points.push(p);
        scalars.push(k.limbs());
        // Independent binary double and add for these synthetic test values.
        let mut acc = Jacobian::identity();
        for limb in k.limbs().iter().rev() {
            for bit in (0..64).rev() {
                acc = acc.double();
                if (limb >> bit) & 1 == 1 {
                    acc = acc.add_mixed(p);
                }
            }
        }
        expected = expected + acc;
        next = if j % 3 == 0 {
            next.double()
        } else {
            next.add_mixed(g)
        };
    }
    assert_eq!(
        msm(&points, &scalars).unwrap().to_affine(),
        expected.to_affine()
    );
}
fn ntt(rng: &mut Rng, i: usize) {
    let orig: Vec<_> = (0..1 << (i % 12)).map(|_| rng.scalar()).collect();
    let mut v = orig.clone();
    fft(&mut v, false).unwrap();
    fft(&mut v, true).unwrap();
    assert_eq!(orig, v);
}

// Individual format conformance checks. Each call has a separate deadline.
// A monitor can terminate even if a parser does not return.
static DEADLINE: AtomicU64 = AtomicU64::new(u64::MAX);
static CASE: AtomicU64 = AtomicU64::new(0);
fn guard(start: Instant) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_millis(10));
            if start.elapsed().as_millis() as u64 > DEADLINE.load(Ordering::SeqCst) {
                eprintln!("format deadline at case {}", CASE.load(Ordering::SeqCst));
                std::process::exit(124);
            }
        }
    });
}
fn formats(data: &[u8], key: bool, rng: &mut Rng, i: usize, start: Instant) {
    let mut b = data.to_vec();
    let offset = rng.next() as usize;
    match (i / 2) % 6 {
        0 => b.truncate(offset % data.len()),
        1 => b.resize(b.len() + 1 + offset % 1024, 0),
        2 => b[offset % 4] ^= 1 << (rng.next() % 8),
        3 => b[16..24].fill(255),
        4 => *b.last_mut().unwrap() ^= 128,
        _ => b[8..12].fill(255),
    }
    CASE.store(i as u64, Ordering::SeqCst);
    let limit = start.elapsed().as_millis() as u64 + 2000;
    DEADLINE.store(limit, Ordering::SeqCst);
    let reject = if key {
        zkey::parse(&b).is_err()
    } else {
        wtns::parse(&b).is_err()
    };
    DEADLINE.store(u64::MAX, Ordering::SeqCst);
    assert!(
        reject && start.elapsed().as_millis() as u64 <= limit,
        "case {i}"
    );
}
fn frames(s: &Scanner, rng: &mut Rng, i: usize) {
    let mut b = [0; 264];
    for part in b[8..].chunks_exact_mut(8) {
        part.copy_from_slice(&rng.next().to_le_bytes());
    }
    let mut n = (rng.next() % 257) as usize;
    let mut size = n;
    match i % 5 {
        0 => size = n + 1,
        1 => {
            b[8..16].copy_from_slice(&2u64.to_be_bytes());
            n = 20 + n % 16;
            size = n;
        }
        2 => {
            b[8..16].copy_from_slice(&(3 + rng.next() % 253).to_be_bytes());
            n = n.max(8);
            size = n;
        }
        3 => {
            n = 16 + n % 16;
            size = n;
        }
        _ => b[8..16].copy_from_slice(&2u64.to_be_bytes()),
    }
    b[4..8].copy_from_slice(&(size as u32).to_le_bytes());
    let result = s.scan(&b[..8 + n]);
    let padded = s.scan_padded(&b[..8 + n]);
    if size != n {
        assert_eq!(padded.err(), Some(wisp_scan::Error::Frame));
        assert_eq!(result.err(), Some(wisp_scan::Error::Frame))
    } else {
        let slots = padded.unwrap();
        assert_eq!(slots.len(), 1);
        assert!(!slots[0].matched && !slots[0].invalid_owned);
        assert!(result.unwrap().is_empty())
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let name = &args[1];
    let budget = Duration::from_secs(args[2].parse().unwrap());
    let mut rng = Rng(SEED);
    let (z, w) = fixture::sample();
    assert!(wtns::parse(&w).is_ok() && zkey::parse(&z).is_ok());
    let rows = std::fs::read("target/field.bin").unwrap();
    assert_eq!(rows.len(), 8192 * 448);
    let g = Affine {
        x: Fq::ONE,
        y: Fq::from_u64(2),
    };
    let fq = |i: usize| {
        Fq::from_montgomery(&include_bytes!("../groth16/tests/vectors/msm2")[i * 32..i * 32 + 32])
            .unwrap()
    };
    let q = Affine {
        x: Fq2(fq(0), fq(1)),
        y: Fq2(fq(2), fq(3)),
    };
    let scanner = Scanner::new(&[17; 64]);
    let edges: Vec<_> = include_str!("../poseidon/tests/edges.txt")
        .lines()
        .map(|x| x.split(' ').collect::<Vec<_>>())
        .collect();
    let mut count = 0;
    let start = Instant::now();
    if name == "formats" {
        guard(start)
    }
    while start.elapsed() < budget || count == 0 {
        match name.as_str() {
            "field" => field(&rows, &mut rng, count),
            "curve" => {
                if count % 2 == 0 {
                    curve(g, &mut rng)
                } else {
                    curve(q, &mut rng)
                }
            }
            "msm" => {
                if count % 2 == 0 {
                    multi(g, &mut rng, (count / 2) % 7)
                } else {
                    multi(q, &mut rng, (count / 2) % 7)
                }
            }
            "ntt" => ntt(&mut rng, count),
            "formats" => {
                let key = count % 2 == 0;
                formats(if key { &z } else { &w }, key, &mut rng, count, start)
            }
            "scan" => frames(&scanner, &mut rng, count),
            "poseidon" => {
                let line = &edges[count % edges.len()];
                let (expected, inputs) = line.split_last().unwrap();
                assert_eq!(
                    poseidon::poseidon_hash_string(inputs)
                        .as_deref()
                        .unwrap_or("reject"),
                    *expected
                );
                let mut v = [P::ZERO; 4];
                for x in &mut v {
                    *x = P::from_le_bytes(rng.scalar().to_le_bytes()).unwrap();
                }
                let v = &v[..1 + count % 4];
                assert_eq!(poseidon::hash(v), poseidon::hash_plain(v));
            }
            _ => panic!("unknown suite"),
        }
        count += 1;
    }
    println!(
        r#"{{"suite":"{name}","seed":{SEED},"seconds":{},"count":{count},"passed":true}}"#,
        start.elapsed().as_secs_f64()
    );
}
