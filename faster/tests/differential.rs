#[path = "../src/bin/common/parallel.rs"]
mod parallel;
use parallel::prove_with_threads;
use wisp_groth16::{fr::Fr, wtns, zkey};
#[test]
#[ignore = "run via tools/compare.mjs with disposable test data only"]
fn fixed() {
    let load = |name| std::fs::read(std::env::var(name).unwrap()).unwrap();
    let key = zkey::parse(&load("CIRCUIT_ZKEY")).unwrap();
    let witness = wtns::parse(&load("TEST_WTNS")).unwrap();
    assert!(prove_with_threads(&key, &witness, Fr::ONE, Fr::ONE, 0).is_err());
    for threads in 1..=8 {
        let p = prove_with_threads(
            &key,
            &witness,
            Fr::from_u64(123456789),
            -Fr::from_u64(987654321),
            threads,
        )
        .unwrap();
        assert_eq!(p.proof_json().as_bytes(), load("EXPECTED_PROOF"));
        assert_eq!(p.public_json().as_bytes(), load("EXPECTED_PUBLIC"));
    }
}
