use wisp_sync::{Fr, Scanner, forest::Forest, note::MerkleTree};
fn rows(n: usize) -> (Vec<u8>, Vec<Fr>) {
    let mut input = Vec::new();
    let mut leaves = Vec::new();
    for i in 0..n {
        let leaf = Fr::from_u64(i as u64 + 5);
        input.extend_from_slice(&(i as u32).to_le_bytes());
        input.extend_from_slice(&0u32.to_le_bytes());
        input.extend_from_slice(&leaf.to_le_bytes());
        leaves.push(leaf);
    }
    (input, leaves)
}
#[test]
fn merge_unaligned_forests() {
    let scanner = Scanner::new(&[0; 64]);
    for n in [0, 1, 2, 7, 16, 31, 65, 257] {
        let (bytes, leaves) = rows(n);
        let full = MerkleTree::new(leaves).unwrap();
        let mut local = Forest::empty(0).unwrap();
        let mut p = 0;
        while p < n {
            let q = (p + 11).min(n);
            let worker = Forest::scan(&scanner, p, q, &bytes[40 * p..40 * q]).unwrap();
            local.append(&worker.save(), q).unwrap();
            p = q;
        }
        assert_eq!(local.finish().unwrap(), full.root().to_le_bytes());
        let mut restored = Forest::empty(0).unwrap();
        restored.append(&local.save(), n).unwrap();
        assert_eq!(restored.finish().unwrap(), local.finish().unwrap());
    }
}
#[test]
fn reject_bad_inputs() {
    let scanner = Scanner::new(&[0; 64]);
    let (mut bytes, _) = rows(2);
    assert!(Forest::scan(&scanner, 0, 1, &bytes).is_err());
    assert!(Forest::scan(&scanner, 0, 2, &bytes[..79]).is_err());
    bytes[8..40].fill(255);
    assert!(Forest::scan(&scanner, 0, 2, &bytes).is_err());
    assert!(Forest::empty(67108865).is_err());
    let mut f = Forest::empty(0).unwrap();
    assert!(f.append(&[0; 9], 0).is_err());
}
