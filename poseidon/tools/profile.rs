// Standalone timers for the original width-three round schedule.
#![allow(dead_code)]
#[path = "../src/field.rs"]
mod field;
#[path = "../src/params.rs"]
mod params;
#[path = "../src/poseidon.rs"]
mod poseidon;
use field::Fr;
use params::{C3, M3};
use std::hint::black_box;

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn profile(kind: usize, count: usize) {
    let mut a = [C3[0], C3[1], C3[2]];
    let mut buf = [0; 77];
    let decimal = a[0].to_decimal();
    for _ in 0..count {
        match kind {
            0 => {
                for _ in 0..828 {
                    a[0] = a[0] * a[1];
                }
            }
            1 => {
                for _ in 0..162 {
                    a[0] = a[0].square();
                }
            }
            2 => {
                for k in C3.chunks_exact(3) {
                    for j in 0..3 {
                        a[j] = a[j] + k[j];
                    }
                }
            }
            3 => {
                for _ in 0..65 {
                    let mut next = [Fr::ZERO; 3];
                    for j in 0..3 {
                        next[j] = a[0] * M3[j * 3] + a[1] * M3[j * 3 + 1] + a[2] * M3[j * 3 + 2];
                    }
                    a = next;
                }
            }
            4 => {
                for _ in 0..81 {
                    a[0] = a[0].square().square() * a[0];
                }
            }
            5 => {
                black_box(Fr::from_decimal(black_box(&decimal)).unwrap());
            }
            6 => {
                black_box(black_box(a[0]).write_decimal(&mut buf));
            }
            7 => {
                black_box(String::from(black_box(decimal.as_str())));
            }
            _ => a[0] = poseidon::hash2(a[0], a[1]),
        }
    }
    black_box(a);
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    let mut results = [0; 9];
    for (kind, result) in results.iter_mut().enumerate() {
        let n = if (5..=7).contains(&kind) {
            200000
        } else {
            1000
        };
        let mut samples = [0; 5];
        for t in &mut samples {
            let start = std::time::Instant::now();
            profile(kind, n);
            *t = start.elapsed().as_nanos() / n as u128;
        }
        samples.sort();
        *result = samples[2];
    }
    println!("{results:?}");
}
