use std::io::{Read, Write};
use wisp_poseidon::{Fr, note::Utxo};

#[inline(never)]
fn entry(io: &mut [[u8; 32]; 4]) {
    let note = Utxo {
        amount: Fr::from_le_bytes(io[0]).unwrap(),
        blinding: Fr::from_le_bytes(io[2]).unwrap(),
        mint: Fr::from_le_bytes(io[3]).unwrap(),
        index: 0,
    };
    io[0] = note
        .commitment(Fr::from_le_bytes(io[1]).unwrap())
        .to_le_bytes();
}

fn main() {
    let raw = std::env::args().nth(1).is_some();
    let mut notes = Vec::new();
    if raw {
        let mut io = [[0; 32]; 4];
        while std::io::stdin().read_exact(&mut io[0]).is_ok() {
            for i in 1..4 {
                std::io::stdin().read_exact(&mut io[i]).unwrap();
            }
            notes.push(io);
        }
    } else {
        for i in 0..1024u64 {
            notes.push([Fr::from_u64(i).to_le_bytes(); 4]);
        }
    }
    assert!(!notes.is_empty());
    let mut work = notes.clone();
    for io in &mut work {
        entry(io);
    }
    let expected = work.clone();
    let mut samples = [0u128; 5];
    for t in 0..5 {
        work.copy_from_slice(&notes);
        let start = std::time::Instant::now();
        for io in &mut work {
            entry(io);
        }
        samples[t] = start.elapsed().as_nanos();
        assert!(work == expected);
    }
    let result = format!("{{\"n\":{},\"batch_ns\":{:?}}}", notes.len(), samples);
    if raw {
        eprintln!("{}", result);
        for io in &work {
            std::io::stdout().write_all(&io[0]).unwrap();
        }
    } else {
        println!("{}", result);
    }
}
