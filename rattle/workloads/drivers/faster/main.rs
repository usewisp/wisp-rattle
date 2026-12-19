// Test fixtures only. Fixed blinders must never be used in production.
use std::{env, fs, time::Instant};
use wisp_groth16::{fr::Fr, wtns, zkey};
mod parallel;
use parallel::prove_with_threads;

fn main() {
    let args: Vec<String> = env::args().collect();
    let z = fs::read(&args[1]).unwrap();
    let w = fs::read(&args[2]).unwrap();
    let threads: usize = args[3].parse().unwrap();
    let r = Fr::from_u64(args[4].parse().unwrap());
    let s = -Fr::from_u64(args[5].parse().unwrap());
    let key = zkey::parse(&z).unwrap();
    let witness = wtns::parse(&w).unwrap();
    let start = Instant::now();
    let proof = prove_with_threads(&key, &witness, r, s, threads).unwrap();
    eprintln!("{}", start.elapsed().as_nanos());
    print!("{}", proof.proof_json());
    fs::write(&args[6], proof.public_json()).unwrap();
}
