use wisp_poseidon::{Fr, note::*, poseidon::hash_plain};

fn bytes(s: &str) -> [u8; 32] {
    std::array::from_fn(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap())
}
fn fr(s: &str) -> Fr {
    Fr::from_decimal(s).unwrap()
}

#[test]
fn privacycash_notes() {
    for line in include_str!("notes.txt").lines() {
        let v: Vec<_> = line.split_whitespace().collect();
        let private = Fr::from_be_bytes_mod_order(bytes(v[0]));
        assert_eq!(private, fr(v[1]));
        let public = public_key(private);
        assert_eq!(public, fr(v[2]));
        let mint = mint_from_address(v[6]).unwrap();
        assert_eq!(mint, mint_field(bytes(v[7])));
        assert_eq!(mint, fr(v[8]));
        let note = Utxo {
            amount: fr(v[3]),
            blinding: fr(v[4]),
            index: v[5].parse().unwrap(),
            mint,
        };
        let commitment = note.commitment(public);
        assert_eq!(commitment, fr(v[9]));
        assert_eq!(signature(private, commitment, note.index), fr(v[10]));
        assert_eq!(note.nullifier(private), fr(v[11]));
        let index = Fr::from_u64(note.index as u64);
        assert_eq!(hash_plain(&[private]), Some(public));
        assert_eq!(
            hash_plain(&[note.amount, public, note.blinding, mint]),
            Some(commitment)
        );
        assert_eq!(hash_plain(&[private, commitment, index]), Some(fr(v[10])));
        assert_eq!(hash_plain(&[commitment, index, fr(v[10])]), Some(fr(v[11])));
    }
    for bad in [
        "",
        "111",
        "111111111111111111111111111111111",
        "11111111111111111111111111111110",
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
    ] {
        assert_eq!(mint_from_address(bad), None);
    }
}

#[test]
fn privacycash_trees() {
    let zeros = zero_values();
    let reference: Vec<_> = include_str!("zeros.txt").lines().map(fr).collect();
    assert_eq!(zeros.as_slice(), reference);
    for level in 0..DEPTH {
        assert_eq!(hash_plain(&[zeros[level]; 2]), Some(zeros[level + 1]));
    }
    let leaves: Vec<_> = include_str!("notes.txt")
        .lines()
        .map(|s| fr(s.split_whitespace().nth(9).unwrap()))
        .collect();
    let mut tree = MerkleTree::new(Vec::new()).unwrap();
    assert_eq!(tree.root(), zeros[DEPTH]);
    assert!(tree.path(0).is_none());
    let mut size = 0;
    for line in include_str!("trees.txt").lines() {
        let v: Vec<_> = line.split_whitespace().collect();
        let count: usize = v[0].parse().unwrap();
        let index: usize = v[1].parse().unwrap();
        if count != size {
            size = count;
            tree = MerkleTree::new(leaves[..size].to_vec()).unwrap();
            assert!(tree.path(size).is_none());
        }
        let root = fr(v[2]);
        assert_eq!(tree.root(), root);
        let mut path = tree.path(index).unwrap();
        for i in 0..DEPTH {
            assert_eq!(path.elements[i], fr(v[4 + i]));
            assert_eq!(path.indices[i], v[3].as_bytes()[i] - b'0');
        }
        assert!(path.verify(leaves[index], root));
        let mut node = leaves[index];
        for i in 0..DEPTH {
            let sibling = path.elements[i];
            let pair = if path.indices[i] == 0 {
                [node, sibling]
            } else {
                [sibling, node]
            };
            node = hash_plain(&pair).unwrap();
        }
        assert_eq!(node, root);
        assert!(!path.verify(leaves[index] + Fr::ONE, root));
        path.indices[0] ^= 1;
        assert!(!path.verify(leaves[index], root));
        path.indices[0] = 2;
        assert!(!path.verify(leaves[index], root));
    }
}
