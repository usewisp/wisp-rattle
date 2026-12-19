use common::parallel::prove_with_threads;
mod common;
use common::{Run, blinder, inputs, write};
use std::{fs, time::Instant};
use wisp_groth16::{wtns, zkey};

fn median(mut values: [f64; 5]) -> f64 {
    values.sort_by(f64::total_cmp);
    values[2]
}

fn main() -> Run<()> {
    let (z, w, dir) = inputs()?;
    let threads = std::env::args()
        .nth(4)
        .unwrap_or_else(|| "1".into())
        .parse::<usize>()?;
    let mut rng = fs::File::open("/dev/urandom")?;
    let mut parse_ms = [0.0; 5];
    let mut prove_ms = [0.0; 5];
    for i in 0..6 {
        let start = Instant::now();
        let key = zkey::parse(&z)?;
        let witness = wtns::parse(&w)?;
        let parsed = start.elapsed().as_secs_f64() * 1000.0;
        let start = Instant::now();
        let proof = prove_with_threads(
            &key,
            &witness,
            blinder(&mut rng)?,
            blinder(&mut rng)?,
            threads,
        )?;
        let proved = start.elapsed().as_secs_f64() * 1000.0;
        if i > 0 {
            parse_ms[i - 1] = parsed;
            prove_ms[i - 1] = proved;
        }
        if i == 5 {
            write(&dir, &proof)?;
        }
    }
    let status = fs::read_to_string("/proc/self/status")?;
    let peak = status
        .lines()
        .find(|s| s.starts_with("VmHWM:"))
        .ok_or("no VmHWM")?
        .split_whitespace()
        .nth(1)
        .ok_or("no peak RSS")?
        .parse::<u64>()?;
    println!(
        "{{\"impl\":\"wisp_groth16\",\"threads\":{threads},\"warmups\":1,\"runs\":5,\"parse_ms\":{:.3},\"prove_ms\":{:.3},\"peak_rss_kib\":{},\"parse_samples_ms\":{:?},\"prove_samples_ms\":{:?}}}",
        median(parse_ms),
        median(prove_ms),
        peak,
        parse_ms,
        prove_ms
    );
    Ok(())
}
