use std::{
    error::Error,
    fs::{self, File},
    io::Read,
    path::Path,
};
use wisp_groth16::{fr::Fr, prove::Proof};

pub type Run<T> = Result<T, Box<dyn Error>>;

pub fn inputs() -> Run<(Vec<u8>, Vec<u8>, String)> {
    let args: Vec<String> = std::env::args().collect();
    if !(4..=5).contains(&args.len()) {
        return Err("expected key.zkey witness.wtns output_directory [threads]".into());
    }
    Ok((fs::read(&args[1])?, fs::read(&args[2])?, args[3].clone()))
}

pub fn blinder(rng: &mut File) -> Run<Fr> {
    loop {
        let mut bytes = [0u8; 32];
        rng.read_exact(&mut bytes)?;
        bytes[31] &= 63;
        if let Some(x) = Fr::from_le_bytes(&bytes) {
            return Ok(x);
        }
    }
}
pub fn write(dir: &str, p: &Proof) -> Run<()> {
    let path = Path::new(dir);
    fs::create_dir_all(path)?;
    fs::write(path.join("proof.json"), p.proof_json())?;
    fs::write(path.join("public.json"), p.public_json())?;
    Ok(())
}
pub mod parallel;
