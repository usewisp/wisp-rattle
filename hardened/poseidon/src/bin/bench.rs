mod workloads;
use std::hint::black_box;
use std::time::Instant;
use wisp_poseidon::{
    Fr,
    note::{DEPTH, MerkleTree, Utxo, mint_field, nullifier, public_key},
};
use workloads::{decimal_chain, raw_chain};

fn note() -> (Fr, Fr) {
    let mut bytes = [0; 32];
    bytes[31] = 1;
    let private = Fr::from_be_bytes_mod_order(black_box(bytes));
    let note = Utxo {
        amount: Fr::ONE,
        blinding: Fr::from_u64(42),
        mint: mint_field(black_box(bytes)),
        index: 1,
    };
    let c = note.commitment(public_key(private));
    (c, nullifier(private, c, note.index))
}

fn main() {
    let mut args = std::env::args().skip(1);
    let n: u32 = args.next().unwrap_or("200000".to_string()).parse().unwrap();
    let k: usize = args.next().unwrap_or("12".to_string()).parse().unwrap();
    assert!(n > 0 && k <= DEPTH);
    black_box(decimal_chain(2000, true));
    let start = Instant::now();
    let digest = decimal_chain(n, false);
    let decimal = (start.elapsed().as_nanos() + n as u128 / 2) / n as u128;

    black_box(raw_chain(2000, true));
    let start = Instant::now();
    let raw = raw_chain(n, false);
    let raw_ns = (start.elapsed().as_nanos() + n as u128 / 2) / n as u128;
    assert_eq!(raw.to_decimal(), digest);

    let count = 1usize << k;
    let mut leaves = Vec::with_capacity(count);
    for i in 0..count {
        leaves.push(Fr::from_u64(i as u64 + 1));
    }
    let index = count - 1;
    let leaf = leaves[index];
    let start = Instant::now();
    let tree = MerkleTree::new(leaves).unwrap();
    let root = tree.root();
    let build = start.elapsed().as_nanos();
    let path = tree.path(index).unwrap();
    let start = Instant::now();
    let verified = path.verify(leaf, root);
    let verify = start.elapsed().as_nanos();
    assert!(verified);

    black_box(note());
    let start = Instant::now();
    let (commitment, nf) = black_box(note());
    let note_ns = start.elapsed().as_nanos();
    println!(
        concat!(
            r#"{{"impl":"wisp_poseidon native","n":{},"chain_digest":"{}","ns_per_hash":{},"raw_ns_per_hash":{},"#,
            r#""depth":{},"k":{},"leaves":{},"root":"{}","build_ns":{},"verify_ns":{},"verified":{},"#,
            r#""commitment":"{}","nullifier":"{}","note_ns":{}}}"#
        ),
        n,
        digest,
        decimal,
        raw_ns,
        DEPTH,
        k,
        count,
        root.to_decimal(),
        build,
        verify,
        verified,
        commitment.to_decimal(),
        nf.to_decimal(),
        note_ns
    );
}
