use std::time::Instant;
use wisp_sync::{Fr, Scanner, forest::Forest};

fn main() {
    let n = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "10000".into())
        .parse::<usize>()
        .unwrap();
    assert!(n <= 1_000_000);
    let mut input = Vec::new();
    for i in 0..n {
        input.extend_from_slice(&(i as u32).to_le_bytes());
        input.extend_from_slice(&0u32.to_le_bytes());
        input.extend_from_slice(&Fr::from_u64(i as u64 + 1).to_le_bytes());
    }
    let scanner = Scanner::new(&[0; 64]);
    let start = Instant::now();
    let tree = Forest::scan(&scanner, 0, n, &input).unwrap();
    let result = tree.finish().unwrap();
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let root = Fr::from_le_bytes(result[..32].try_into().unwrap()).unwrap();
    println!(
        "{{\"leaves\":{},\"ms\":{},\"frontierBytes\":{},\"root\":\"{}\"}}",
        n,
        ms,
        tree.save().len(),
        root.to_decimal()
    );
}
