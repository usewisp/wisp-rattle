use std::{env, fs, time::Instant};
use wisp_e2e::{wkey, zkey};
fn median<T>(run: impl Fn() -> T) -> f64 {
    let mut samples = [0.0; 5];
    drop(std::hint::black_box(run()));
    for s in &mut samples {
        let start = Instant::now();
        let value = std::hint::black_box(run());
        *s = start.elapsed().as_secs_f64() * 1000.0;
        drop(value);
    }
    samples.sort_by(f64::total_cmp);
    samples[2]
}
fn main() {
    let args: Vec<_> = env::args().collect();
    let z = fs::read(&args[1]).unwrap();
    let k = zkey::parse(&z).unwrap();
    let ids = if args.len() == 4 {
        fs::read(&args[2]).unwrap().try_into().unwrap()
    } else {
        [0; 64]
    };
    let w = wkey::encode(&k, &ids).unwrap();
    if args.len() == 4 {
        fs::write(&args[3], &w).unwrap();
    }
    let a = median(|| zkey::parse(&z).unwrap());
    let b = median(|| wkey::parse(&w, &ids).unwrap());
    println!(
        r#"{{"zkey_bytes":{},"wkey_bytes":{},"zkey_ms":{a},"wkey_ms":{b}}}"#,
        z.len(),
        w.len()
    );
}
