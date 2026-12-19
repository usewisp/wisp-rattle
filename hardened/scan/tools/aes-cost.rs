// Standalone serial encryption chain. Key setup is outside the loop.
use std::{hint::black_box, time::Instant};
use wisp_scan::aes::Aes;
fn main() {
    let mut x = [0; 16];
    for n in [16, 32] {
        let aes = Aes::new(&[0; 32][..n]).unwrap();
        for i in 0..6 {
            let t = Instant::now();
            for _ in 0..200000 {
                x = aes.block(x);
            }
            black_box(x);
            if i > 0 {
                println!("{} {}", 8 * n, t.elapsed().as_nanos() as f64 / 200000.);
            }
        }
    }
}
