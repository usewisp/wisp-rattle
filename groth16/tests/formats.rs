use wisp_groth16::{fr::Fr, wtns, zkey};
#[test]
#[ignore = "requires circuit2.zkey"]
fn real_key() {
    let mut bytes =
        std::fs::read(std::env::var("CIRCUIT_ZKEY").unwrap_or("circuit2.zkey".into()))
            .unwrap();
    let k = zkey::parse(&bytes).unwrap();
    assert_eq!(k.query_counts(), [33862, 33862, 33862, 33854, 65536]);
    assert_eq!(k.ic().len(), 8);
    assert_eq!(k.public_count(), 7);
    assert_eq!(k.coefficient_count(), 32474);
    assert!(!k.gamma().is_identity());
    for i in [0, 4, 16, 2048, bytes.len() - 1] {
        assert!(zkey::parse(&bytes[..i]).is_err());
    }
    bytes[24] = 2;
    assert!(zkey::parse(&bytes).is_err());
    bytes[24] = 1;
    bytes[16..24].fill(255);
    assert!(zkey::parse(&bytes).is_err());
}
#[test]
fn witness() {
    let mut b = b"wtns".to_vec();
    for x in [2u32, 2, 1, 40, 0, 32] {
        b.extend(x.to_le_bytes());
    }
    for x in Fr::MODULUS {
        b.extend(x.to_le_bytes());
    }
    for x in [2u32, 2, 64, 0] {
        b.extend(x.to_le_bytes());
    }
    b.extend(Fr::ONE.to_le_bytes());
    b.extend((-Fr::ONE).to_le_bytes());
    assert_eq!(wtns::parse(&b).unwrap(), vec![Fr::ONE, -Fr::ONE]);
    for i in 0..b.len() {
        assert!(wtns::parse(&b[..i]).is_err());
    }
    *b.last_mut().unwrap() = 255;
    assert!(wtns::parse(&b).is_err());
}
