use wisp_scan::{
    Error, Fr, Scanner, balance,
    note::{self, MerkleTree},
};
fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
#[test]
#[ignore = "needs the reference SDK and WiSP's note codec: run with --ignored where they are installed"]
fn offline_balance_and_paths() {
    let output = std::process::Command::new("node")
        .arg("tools/recovery.mjs")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let mut rows = std::str::from_utf8(&output.stdout).unwrap().lines();
    let scanner = Scanner::new(hex(rows.next().unwrap()).as_slice().try_into().unwrap());
    let bytes = hex(rows.next().unwrap());
    let mut hits = scanner.scan(&bytes).unwrap();
    assert_eq!(hits.len(), 24);
    for bad in rows.next().unwrap().split_whitespace() {
        assert_eq!(
            scanner.trial(9, &hex(bad)).err(),
            Some(Error::InvalidOwned(9))
        );
    }
    let leaves: Vec<_> = rows
        .next()
        .unwrap()
        .split_whitespace()
        .map(|s| Fr::from_decimal(s).unwrap())
        .collect();
    let tree = MerkleTree::new(leaves.clone()).unwrap();
    let (root, total) = rows.next().unwrap().split_once(' ').unwrap();
    assert_eq!(tree.root().to_decimal(), root);
    let mut flags = Vec::new();
    let mut pairs = Vec::new();
    for hit in &hits {
        let mut data = rows.next().unwrap().split_whitespace();
        let index = data.next().unwrap().parse::<usize>().unwrap();
        assert_eq!(index, hit.index as usize);
        let pair = scanner.hashes(hit).unwrap();
        assert_eq!(pair.commitment, leaves[index]);
        assert_eq!(pair.nullifier.to_decimal(), data.next().unwrap());
        let slot = data.next().unwrap();
        flags.push([slot == "0", slot == "1"]);
        let mut path = tree.path(index).unwrap();
        assert!(path.verify(pair.commitment, tree.root()));
        for j in 0..26 {
            assert_eq!(path.elements[j].to_decimal(), data.next().unwrap());
            assert_eq!(path.indices[j] as usize, (index >> j) & 1);
        }
        path.indices[0] ^= 1;
        assert!(!path.verify(pair.commitment, tree.root()));
        pairs.push(pair);
    }
    assert!(rows.next().is_none());
    let mint = note::decode_address(note::SOL_MINT).unwrap();
    assert_eq!(
        balance(&hits, &pairs, &flags, mint).unwrap().to_string(),
        total
    );
    assert_eq!(balance(&hits, &pairs, &[], mint), Err(Error::Evidence));
    pairs[1].commitment = pairs[0].commitment;
    assert_eq!(balance(&hits, &pairs, &flags, mint), Err(Error::Duplicate));
    hits[1].index = hits[0].index;
    assert_eq!(
        balance(&hits, &pairs, &flags, mint),
        Err(Error::InvalidIndex)
    );
    let mut rest = &bytes[..];
    while !rest.is_empty() {
        let i = u32::from_le_bytes(rest[..4].try_into().unwrap());
        let n = u32::from_le_bytes(rest[4..8].try_into().unwrap()) as usize;
        let mut row = rest[8..8 + n].to_vec();
        for j in 0..row.len() {
            row[j] ^= 1;
            assert!(scanner.trial(i, &row).unwrap().is_none());
            row[j] ^= 1;
        }
        rest = &rest[n + 8..];
    }
    assert_eq!(
        scanner.scan(&bytes[..bytes.len() - 1]).err(),
        Some(Error::Frame)
    );
    assert_eq!(scanner.scan(&[0; 16]).err(), Some(Error::InvalidIndex));
    assert_eq!(scanner.trial(1 << 26, &[]).err(), Some(Error::InvalidIndex));
    assert!(scanner.scan(&[0; 8]).unwrap().is_empty());
}
