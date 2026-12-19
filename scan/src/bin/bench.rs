//! Input on stdin is a synthetic signature followed by framed records.
use std::{
    fmt::Write,
    io::{self, Read},
    time::Instant,
};
use wisp_scan::Scanner;
fn main() {
    let mut input = io::stdin().lock();
    let mut signature = [0; 64];
    input.read_exact(&mut signature).unwrap();
    let mut bytes = Vec::new();
    input.read_to_end(&mut bytes).unwrap();
    let mut count = 0;
    let mut rest = &bytes[..];
    while !rest.is_empty() {
        let len = u32::from_le_bytes(rest[4..8].try_into().unwrap()) as usize;
        rest = &rest[8..][len..];
        count += 1;
    }
    let scanner = Scanner::new(&signature);
    let mut out = Vec::new();
    let mut scans = Vec::new();
    let mut hashes = Vec::new();
    for _ in 0..4 {
        let start = Instant::now();
        let hits = scanner.scan(&bytes).unwrap();
        let split = Instant::now();
        scanner.encode(&hits, &mut out).unwrap();
        let end = Instant::now();
        scans.push((split - start).as_secs_f64() * 1000.);
        hashes.push((end - split).as_secs_f64() * 1000.);
    }
    let mut hex = String::new();
    for b in out {
        write!(&mut hex, "{b:02x}").unwrap();
    }
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let peak = status
        .lines()
        .find(|l| l.starts_with("VmHWM:"))
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    println!(
        r#"{{"count":{count},"scan":{scans:?},"hash":{hashes:?},"peakKiB":{peak},"hex":"{hex}"}}"#
    );
}
