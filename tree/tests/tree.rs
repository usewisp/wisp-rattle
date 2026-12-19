use wisp_tree::{BLOCK, DEPTH, Fr, Mode::*, Tree, block, matches_root};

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

#[test]
fn reference() {
    let data = std::fs::read_to_string("tests/reference.txt").unwrap();
    let mut lines = data.lines().peekable();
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
            let mut tree = Tree::build(mode, leaves(n), &watched).unwrap();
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
}

#[test]
fn incremental() {
    let mut v = leaves(137);
    v[17] = v[2];
    let mut t = Tree::build(Compact, vec![], &[]).unwrap();
    let mut f = Tree::build(Full, vec![], &[]).unwrap();
    assert_eq!(f.root(), t.root());
    let mut ws = vec![];
    for n in [0, 1, 2, 3, 7, 11, 16, 17, 19, 32, 65, 99, 137] {
        let old = t.len();
        let extra: Vec<_> = (old..n).step_by(3).collect();
        ws.extend_from_slice(&extra);
        for tree in [&mut t, &mut f] {
            assert!(tree.append(&v[old..n], &[n]).is_err());
            assert_eq!(tree.len(), old);
            tree.append(&v[old..n], &extra).unwrap();
        }
        if n > 11 {
            t.watch(5).unwrap();
        }
        let fresh = Tree::build(Full, v[..n].to_vec(), &[]).unwrap();
        assert_eq!(fresh.root(), t.root());
        assert_eq!(fresh.root(), f.root());
        for &i in &ws {
            assert_eq!(t.cached_path(i), fresh.path(i));
            assert_eq!(f.path(i), fresh.path(i));
        }
        if n > 11 {
            assert_eq!(t.cached_path(5), f.path(5));
        }
    }
    assert_eq!(t.index_of(v[17]), Some(2));
    assert_eq!(t.path(136), f.path(136));
    assert!(t.watch(137).is_err());
}

#[test]
fn parts() {
    let v = leaves(BLOCK * 2 + 91);
    let ws = [0, 3, BLOCK - 1, BLOCK, BLOCK * 2 + 5];
    let n = v.len() - 1;
    let fresh = Tree::build(Full, v.clone(), &[]).unwrap();
    for m in [Full, Compact] {
        let mut data = vec![];
        for (j, chunk) in v[..n].chunks(BLOCK).enumerate() {
            let local: Vec<_> = ws
                .iter()
                .filter(|&&i| i / BLOCK == j)
                .map(|i| i % BLOCK)
                .collect();
            data.extend(block(m, chunk, &local).unwrap());
        }
        assert!(Tree::assemble(m, v[..n].to_vec(), &ws, &data[1..]).is_err());
        let mut t = Tree::assemble(m, v[..n].to_vec(), &ws, &data).unwrap();
        t.append(&v[n..], &[n]).unwrap();
        assert_eq!(t.root(), fresh.root());
        for i in ws {
            assert_eq!(t.cached_path(i), fresh.path(i));
        }
        assert_eq!(t.cached_path(n), fresh.path(n));
    }
}

#[test]
fn snapshot() {
    let v = leaves(103);
    let fresh = Tree::build(Full, v.clone(), &[]).unwrap();
    for m in [Full, Compact] {
        for n in [0, 1, 3, 16, 33, 99] {
            let mut ws: Vec<_> = (0..n).step_by(7).collect();
            let t = Tree::build(m, v[..n].to_vec(), &ws).unwrap();
            let data = t.save().unwrap();
            for pos in [0, 4, 6, 8, 12, 16, 48, data.len() - 1] {
                let mut bad = data.clone();
                bad[pos] ^= 1;
                assert!(Tree::load(&bad).is_err());
                assert!(Tree::load(&data[..pos]).is_err());
            }
            let mut loaded = Tree::load(&data).unwrap();
            assert_eq!(loaded.save().unwrap(), data);
            loaded.append(&v[n..], &[n]).unwrap();
            assert_eq!(loaded.root(), fresh.root());
            ws.push(n);
            for i in ws {
                assert_eq!(loaded.cached_path(i), fresh.path(i));
            }
        }
    }
}

#[test]
fn reserved_and_bounds() {
    let v = leaves(91);
    for mode in [Full, Compact] {
        let mut t = Tree::build(mode, vec![], &[]).unwrap();
        assert!(t.reserve_append(usize::MAX, 0).is_err());
        assert!(t.reserve_append(90, 91).is_err());
        assert!(t.append(&v, &[2, 2]).is_err());
        assert!(t.append(&v, &[5, 0]).is_err());
        assert!(t.is_empty());
        t.reserve_append(v.len(), 3).unwrap();
        let size = t.bytes();
        t.append(&v[..15], &[0, 7]).unwrap();
        t.append(&v[15..], &[90]).unwrap();
        assert_eq!(size, t.bytes());
        assert_eq!(t.root(), Tree::build(Full, v.clone(), &[]).unwrap().root());
        for i in [0, 7, 90] {
            assert!(t.cached_path(i).unwrap().verify(v[i], t.root()));
        }
    }
}

#[test]
fn snapshot_rejects_inconsistent_header_even_with_checksum() {
    for mode in [Full, Compact] {
        let tree = Tree::build(mode, leaves(7), &[2]).unwrap();
        let mut data = tree.save().unwrap();
        let end = data.len() - 8;
        data[16..48].fill(0);
        let mut sum = 0xcbf29ce484222325u64;
        for &b in &data[..end] {
            sum = (sum ^ b as u64).wrapping_mul(0x100000001b3);
        }
        data[end..].copy_from_slice(&sum.to_le_bytes());
        assert!(matches!(Tree::load(&data), Err(wisp_tree::Error::Root)));
    }
}
