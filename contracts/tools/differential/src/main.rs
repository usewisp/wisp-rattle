use std::io::Write;
use std::process::{Command, Stdio};
use wisp_poseidon::Fr;
use wisp_poseidon::note::{self, MerklePath, Utxo};

const COUNT: u32 = 1024;

// Reproducible synthetic data, with rejection sampling for field elements.
struct Samples(u64);

impl Samples {
    fn word(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn element(&mut self) -> Fr {
        loop {
            let mut bytes = [0; 32];
            for part in bytes.chunks_exact_mut(8) {
                part.copy_from_slice(&self.word().to_le_bytes());
            }
            bytes[31] &= 63;
            if let Some(x) = Fr::from_le_bytes(bytes) {
                return x;
            }
        }
    }
}

fn main() {
    let binary = std::env::args().nth(1).expect("path to Rattle binary");
    let mut rng = Samples(0xd157_26aa_5e37_091b);
    let mut input = COUNT.to_le_bytes().to_vec();
    let mut expected = Vec::new();
    for i in 0..COUNT {
        let [amount, public, blinding, mint, private] = std::array::from_fn(|_| rng.element());
        let index = rng.word() as u32;
        let note = Utxo {
            amount,
            blinding,
            mint,
            index,
        };
        let path = MerklePath {
            elements: std::array::from_fn(|_| rng.element()),
            indices: std::array::from_fn(|j| ((index >> j) & 1) as u8),
        };
        let leaf = note.commitment(public);
        let root = path.root(leaf).unwrap();
        let candidate = if i % 2 == 0 { root } else { root + Fr::ONE };
        let valid = path.verify(leaf, candidate);
        assert_eq!(valid, i % 2 == 0);

        for x in [amount, public, blinding, mint, private] {
            input.extend(x.to_le_bytes());
        }
        input.extend(index.to_le_bytes());
        for x in path.elements {
            input.extend(x.to_le_bytes());
        }
        input.extend(candidate.to_le_bytes());
        expected.push((
            [
                leaf,
                note::nullifier(private, leaf, index),
                note.nullifier(private),
                root,
            ],
            valid,
        ));
    }

    let mut child = Command::new(binary)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut pipe = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || pipe.write_all(&input));
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "Rattle process {}", output.status);
    writer.join().unwrap().unwrap();
    assert_eq!(output.stdout.len(), expected.len() * 129);
    for (i, ((fields, valid), row)) in expected
        .into_iter()
        .zip(output.stdout.chunks_exact(129))
        .enumerate()
    {
        for (j, x) in fields.iter().enumerate() {
            assert_eq!(
                &row[j * 32..][..32],
                &x.to_le_bytes(),
                "case {i}, field {j}"
            );
        }
        assert_eq!(row[128], valid as u8, "case {i}, verify");
    }
    println!(
        "{COUNT} cases matched for commitment, nullifier, note_nullifier, root and verify (512 true, 512 false)"
    );
}
