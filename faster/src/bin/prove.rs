use common::parallel::prove_with_threads;
mod common;
use common::{Run, blinder, inputs, write};
use wisp_groth16::{wtns, zkey};

fn main() -> Run<()> {
    let (z, w, dir) = inputs()?;
    let threads = std::env::args()
        .nth(4)
        .unwrap_or_else(|| "1".into())
        .parse::<usize>()?;
    let key = zkey::parse(&z)?;
    let witness = wtns::parse(&w)?;
    let mut rng = std::fs::File::open("/dev/urandom")?;
    let proof = prove_with_threads(
        &key,
        &witness,
        blinder(&mut rng)?,
        blinder(&mut rng)?,
        threads,
    )?;
    write(&dir, &proof)
}
