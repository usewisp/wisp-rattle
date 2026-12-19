use wisp_poseidon::{Fr, field::MODULUS, poseidon::*};

fn fr(text: &str) -> Fr {
    Fr::from_decimal(text).unwrap()
}

#[test]
fn arithmetic_and_bytes() {
    for line in include_str!("field.txt").lines() {
        let v: Vec<_> = line.split_whitespace().collect();
        let (x, y) = (fr(v[0]), fr(v[1]));
        assert_eq!((x + y).to_decimal(), v[2]);
        assert_eq!((x - y).to_decimal(), v[3]);
        assert_eq!((x * y).to_decimal(), v[4]);
        assert_eq!(x.pow([37, 0, 0, 0]).to_decimal(), v[5]);
        assert_eq!(x.square(), x * x);
        assert_eq!(x * x.inverse().unwrap(), Fr::ONE);
        assert_eq!(x + (-x), Fr::ZERO);
        let bytes = x.to_le_bytes();
        for i in 0..32 {
            let pos = 62 - i * 2;
            assert_eq!(
                bytes[i],
                u8::from_str_radix(&v[6][pos..pos + 2], 16).unwrap()
            );
        }
        assert_eq!(Fr::from_le_bytes(bytes), Some(x));
    }
}

#[test]
fn boundaries() {
    assert_eq!(Fr::ZERO.inverse(), None);
    assert_eq!(Fr::ZERO.pow([0; 4]), Fr::ONE);
    assert_eq!(Fr::ZERO.to_decimal(), "0");
    assert_eq!(Fr::ONE.to_decimal(), "1");
    let last = -Fr::ONE;
    assert_eq!(last.square(), Fr::ONE);
    assert_eq!(last + last, -Fr::from_u64(2));
    assert_eq!(Fr::from_le_bytes([255; 32]), None);
    let mut p = [0; 32];
    for (i, w) in MODULUS.iter().enumerate() {
        p[8 * i..8 * i + 8].copy_from_slice(&w.to_le_bytes());
    }
    assert_eq!(Fr::from_le_bytes(p), None);
    p[0] -= 1;
    assert_eq!(Fr::from_le_bytes(p), Some(last));
    for invalid in ["", "+", "_1", "+_1", " 1", "1 ", "++1"] {
        assert_eq!(Fr::from_decimal(invalid), None);
    }
    for n in 0..77 {
        let s = format!("1{}", "0".repeat(n));
        assert_eq!(fr(&s).to_decimal(), s);
    }
    assert_eq!(hash(&[]), None);
    assert_eq!(hash(&[Fr::ONE; 5]), None);
    assert_eq!(poseidon_hash_string(&[]), None);
    assert_eq!(poseidon_hash_string(&["0"; 5]), None);
}

#[test]
fn hasher_edges() {
    for line in include_str!("edges.txt").lines() {
        let mut v: Vec<_> = line.split_whitespace().collect();
        let expected = v.pop().unwrap();
        assert_eq!(
            poseidon_hash_string(&v).as_deref().unwrap_or("reject"),
            expected
        );
    }
}

#[test]
fn hasher_random() {
    let vectors =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/poseidon.txt"))
            .unwrap();
    let mut counts = [0; 4];
    for line in vectors.lines() {
        let mut v: Vec<_> = line.split_whitespace().collect();
        let expected = v.pop().unwrap();
        counts[v.len() - 1] += 1;
        assert_eq!(poseidon_hash_string(&v).unwrap(), expected, "{line}");
    }
    assert_eq!(counts, [10000; 4]);
}

#[test]
fn circom_known_answers() {
    let (a, b, c, d) = (Fr::ONE, Fr::from_u64(2), Fr::from_u64(3), Fr::from_u64(4));
    assert_eq!(hash_plain(&[a, b]), Some(hash2(a, b)));
    assert_eq!(hash_plain(&[a, b, c, d]), Some(hash4(a, b, c, d)));
    assert_eq!(
        hash2(a, b).to_decimal(),
        "7853200120776062878684798364095072458815029376092732009249414926327459813530"
    );
    assert_eq!(
        hash4(a, b, c, d).to_decimal(),
        "18821383157269793795438455681495246036402687001665670618754263018637548127333"
    );
}

#[test]
fn dense_matches_sparse() {
    for name in ["poseidon", "edges"] {
        let vectors = std::fs::read_to_string(format!("tests/{name}.txt")).unwrap();
        for line in vectors.lines() {
            let mut v: Vec<_> = line.split_whitespace().collect();
            let expected = v.pop().unwrap();
            let inputs: Option<Vec<_>> = v.iter().map(|s| Fr::from_decimal(s)).collect();
            let dense = inputs.as_deref().and_then(hash_plain);
            assert_eq!(dense, hash_decimal(&v), "{line}");
            assert_eq!(
                dense.map(Fr::to_decimal).as_deref().unwrap_or("reject"),
                expected
            );
        }
    }
}

#[test]
fn decimal_chunks() {
    for len in 1..=76 {
        let s = "9".repeat(len);
        let separated = "9__".repeat(len);
        let x = fr(&s);
        assert_eq!(x.to_decimal(), s);
        assert_eq!(fr(&format!("+{}{}", "0".repeat(105), separated)), x);
        assert_eq!(x.square(), x * x);
        assert!(Fr::from_decimal(&format!("{s}_x")).is_none());
    }
    assert!(Fr::from_decimal(&"9".repeat(1000)).is_none());
    assert_eq!(fr(&"0".repeat(1000)), Fr::ZERO);
    let last = -Fr::ONE;
    assert_eq!(fr(&last.to_decimal()), last);
}
