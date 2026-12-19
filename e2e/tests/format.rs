use std::fs;
use wisp_e2e::{wkey, zkey};

#[test]
fn roundtrip_and_corruption() {
    let source = match fs::read(std::env::var("CIRCUIT_ZKEY").unwrap_or("circuit2.zkey".into())) { Ok(bytes) => bytes, Err(_) => { eprintln!("circuit2.zkey not found (set CIRCUIT_ZKEY): skipped"); return; } };
    let original = zkey::parse(&source).unwrap();
    let ids = [42; 64];
    let bytes = wkey::encode(&original, &ids).unwrap();
    assert_eq!(bytes, wkey::encode(&original, &ids).unwrap());
    let parsed = wkey::parse(&bytes, &ids).unwrap();
    assert_eq!(original.query_counts(), parsed.query_counts());
    assert_eq!(original.coefficient_count(), parsed.coefficient_count());
    assert_eq!(original.public_count(), parsed.public_count());
    assert!(parsed.ic().is_empty());
    assert_eq!(bytes, wkey::encode(&parsed, &ids).unwrap());
    for n in [0, 7, 71, 92, 540, bytes.len() - 1] {
        assert!(wkey::parse(&bytes[..n], &ids).is_err());
    }
    let mut bad = bytes;
    for index in [0, 4, 8, 40, 75, 79, 83, 87, 91] {
        bad[index] ^= 0xff;
        assert!(wkey::parse(&bad, &ids).is_err());
        bad[index] ^= 0xff;
    }
    bad.push(0);
    assert!(wkey::parse(&bad, &ids).is_err());
    bad.pop();
    let entry = 92 + 448 + 64;
    for index in [92 + 31, 540 + 31, entry, entry + 4] {
        let original = bad[index];
        bad[index] = 255;
        assert!(wkey::parse(&bad, &ids).is_err());
        bad[index] = original;
    }
}

#[test]
fn infinity_counts_and_bitmaps() {
    let z = match fs::read(std::env::var("CIRCUIT_ZKEY").unwrap_or("circuit2.zkey".into())) { Ok(bytes) => bytes, Err(_) => { eprintln!("circuit2.zkey not found (set CIRCUIT_ZKEY): skipped"); return; } };
    let k = zkey::parse(&z).unwrap();
    let packed = wkey::encode(&k, &[0; 64]).unwrap();
    let mut data = &packed[92 + 448 + 2 * 32 + 5 * k.coefficient_count()..];
    let mut offset = 12;
    let mut counts = Vec::new();
    while offset < z.len() {
        let id = u32::from_le_bytes(z[offset..offset + 4].try_into().unwrap());
        let len = u64::from_le_bytes(z[offset + 4..offset + 12].try_into().unwrap()) as usize;
        offset += 12;
        if (5..=9).contains(&id) {
            let width = if id == 7 { 128 } else { 64 };
            let (mask, mut points) = data.split_at((len / width).div_ceil(8));
            let mut count = 0;
            for (i, p) in z[offset..offset + len].chunks_exact(width).enumerate() {
                let present = p.iter().any(|&v| v != 0);
                assert_eq!(mask[i / 8] & (1 << (i % 8)) != 0, present);
                if present {
                    assert_eq!(p, &points[..width]);
                    points = &points[width..];
                } else {
                    count += 1;
                }
            }
            counts.push(count);
            data = points;
        }
        offset += len;
    }
    assert!(data.is_empty());
    assert_eq!(counts, [17873, 23090, 23090, 0, 0]);
}
