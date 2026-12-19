// Binary test protocol. Each field is canonical little endian.
use field::Fr;
use merkle::Path;
use std::io::{self, Read, Write};

fn element() -> Fr {
    let mut bytes = [0u8; 32];
    io::stdin().read_exact(&mut bytes).unwrap();
    field::from_le_bytes(bytes).unwrap()
}

fn word() -> u32 {
    let mut bytes = [0u8; 4];
    io::stdin().read_exact(&mut bytes).unwrap();
    u32::from_le_bytes(bytes)
}

fn emit(x: Fr) {
    io::stdout().write_all(&field::to_le_bytes(x)).unwrap();
}

fn check_lanes<const T: usize>(state: [Fr; T]) {
    assert!(T >= 2 && T <= 5);
    let dense = poseidon::plain(state);
    let compressed = sparse::sparse(state);
    for j in 0..T {
        assert!(field::equal(dense[j], compressed[j]));
    }
}

fn main() {
    let count = word();
    for _ in 0..count {
        let amount = element();
        let public = element();
        let blinding = element();
        let mint = element();
        let private = element();
        check_lanes([amount, public]);
        check_lanes([amount, public, blinding]);
        check_lanes([amount, public, blinding, mint]);
        check_lanes([amount, public, blinding, mint, private]);
        let index = word();
        let mut path = Path { siblings: [field::zero(); 26], bits: [false; 26] };
        for i in 0..26 {
            path.siblings[i] = element();
            path.bits[i] = (index >> i) & 1 != 0;
        }
        let expected = element();
        let digest = notes::commitment(amount, public, blinding, mint);
        emit(digest);
        emit(notes::nullifier(private, digest, index));
        emit(notes::note_nullifier(amount, private, blinding, mint, index));
        emit(merkle::root(digest, &path));
        let ok = merkle::verify(expected, digest, &path);
        io::stdout().write_all(&[ok as u8]).unwrap();
    }
    io::stdout().flush().unwrap();
}
