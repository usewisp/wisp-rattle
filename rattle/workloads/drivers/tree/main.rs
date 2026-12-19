use wisp_tree::{DEPTH, Fr, Mode::*, Tree, matches_root};

fn leaves(n: usize) -> Vec<Fr> {
    (1..=n as u32)
        .map(|i| {
            let mut bytes = [0; 32];
            bytes[..4].copy_from_slice(&i.to_le_bytes());
            bytes[28..].copy_from_slice(&i.to_le_bytes());
            Fr::from_le_bytes(bytes).unwrap()
        })
        .collect()
}

fn main() {
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = data.lines().peekable();
    let mut roots = Vec::new();
    for n in [1, 2, 3, 33, 4097, 100000] {
        let mut header = lines.next().unwrap().split_whitespace();
        assert_eq!(header.next().unwrap(), n.to_string());
        let root = Fr::from_decimal(header.next().unwrap()).unwrap();
        let mut cases = vec![];
        while lines
            .peek()
            .is_some_and(|s| s.split_whitespace().count() > 2)
        {
            cases.push(lines.next().unwrap().split_whitespace().collect::<Vec<_>>());
        }
        let mut watched: Vec<usize> = cases.iter().map(|c| c[0].parse().unwrap()).collect();
        watched.sort_unstable();
        assert!(!watched.is_empty());
        for mode in [Full, Compact] {
            let input = leaves(n);
            let start = std::time::Instant::now();
            let mut tree = Tree::build(mode, input, &watched).unwrap();
            let ns = start.elapsed().as_nanos();
            if n == 100000 { eprintln!("{}", ns); }
            roots.push(tree.root().to_decimal());
            assert_eq!(tree.root(), root);
            assert!(matches_root(root, &[Fr::ONE, tree.root()]));
            assert!(!matches_root(root, &[Fr::ZERO]));
            for c in &cases {
                let i = c[0].parse().unwrap();
                let leaf = tree.leaf(i).unwrap();
                assert_eq!(tree.index_of(leaf), Some(i));
                let p = tree.cached_path(i).unwrap();
                assert_eq!(c.len(), DEPTH + 2);
                for j in 0..DEPTH {
                    assert_eq!(p.indices[j], c[1].as_bytes()[j] - b'0');
                    assert_eq!(p.elements[j].to_decimal(), c[2 + j]);
                }
                assert!(p.verify(leaf, root));
                let mut bad = p;
                bad.indices[0] = 2;
                assert!(!bad.verify(leaf, root));
                assert!(!p.verify(leaf + Fr::ONE, root));
            }
            assert!(tree.path(n).is_none());
            assert_eq!(tree.index_of(Fr::ZERO), None);
            if n == 100000 {
                let first = tree.leaf(31).unwrap();
                let second = tree.leaf(65536).unwrap();
                tree.append(&[second, first, Fr::ZERO], &[n + 1]).unwrap();
                assert_eq!(tree.index_of(first), Some(31));
                assert_eq!(tree.index_of(second), Some(65536));
                assert_eq!(tree.index_of(Fr::ZERO), Some(n + 2));
                assert!(tree.cached_path(n + 1).unwrap().verify(first, tree.root()));
            }
        }
    }
    assert!(lines.next().is_none());
    println!(r#"{{"roots":{:?}}}"#, roots);
}
