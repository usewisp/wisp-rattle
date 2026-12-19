use wisp_scan::{Error, Fr, Scanner, aes::Aes, digest::Hmac, note::SOL_MINT};

const TEST: [u8; 64] = [23; 64];

fn legacy(text: &str) -> Vec<u8> {
    let iv = [17; 16];
    let mut bytes = text.as_bytes().to_vec();
    Aes::new(&TEST[..16]).unwrap().ctr(iv, &mut bytes);
    let tag = Hmac::new(&TEST[16..31]).tag_iv(iv, &bytes);
    [&iv[..], &tag[..16], &bytes].concat()
}

#[test]
fn authenticated_decimal_boundaries() {
    let scanner = Scanner::new(&TEST);
    let last = (-Fr::ONE).to_decimal();
    let text = format!("{}|{last}|9999999999|{SOL_MINT}", u64::MAX);
    let hit = scanner.trial(42, &legacy(&text)).unwrap().unwrap();
    assert_eq!(hit.blinding, -Fr::ONE);
    assert_eq!(hit.prediction, 9999999999);
    assert_eq!(hit.amount, u64::MAX);
    assert_eq!(hit.mint[31], 1);
    let zero = legacy(&format!("0|0|0|{SOL_MINT}"));
    assert_eq!(scanner.trial(42, &zero).unwrap().unwrap().amount, 0);
    for bad in [
        "18446744073709551616|0|1",
        "1|21888242871839275222246405745257275088548364400416034343698204186575808495617|1",
        "1|999999999999999999999999999999999999999999999999999999999999999999999999999999|0",
        "01|2|3",
        "0|+2|3",
        "0|2_|3",
        "0|2|03",
        "0|2|10000000000",
        "0||0",
        "1|2|3|4",
        "1|2",
    ] {
        let b = legacy(&format!("{bad}|{SOL_MINT}"));
        assert_eq!(scanner.trial(42, &b).err(), Some(Error::InvalidOwned(42)));
    }
    for bad in [
        "1111111111111111111111111111111",
        "111111111111111111111111111111110",
        "111111111111111111111111111111111",
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
    ] {
        assert_eq!(
            scanner.trial(42, &legacy(&format!("1|2|0|{bad}"))).err(),
            Some(Error::InvalidOwned(42))
        );
    }
}

#[test]
fn framing_and_tag_rejections() {
    let scanner = Scanner::new(&TEST);
    let good = legacy(&format!("1|2|3|{SOL_MINT}"));
    for n in 0..good.len() {
        assert!(scanner.trial(0, &good[..n]).unwrap().is_none());
    }
    let mut frame = vec![0; 4];
    frame.extend((good.len() as u32).to_le_bytes());
    frame.extend(&good);
    for n in 1..frame.len() {
        assert_eq!(scanner.scan(&frame[..n]).err(), Some(Error::Frame));
    }
    let hits = scanner.scan(&frame).unwrap();
    let mut out = vec![9; 512];
    scanner.encode(&hits, &mut out).unwrap();
    assert_eq!(out.len(), 149);
    scanner.encode(&[], &mut out).unwrap();
    assert!(out.is_empty());
    for version in 3..=255u64 {
        let mut data = good.clone();
        data[..8].copy_from_slice(&version.to_be_bytes());
        assert!(scanner.trial(0, &data).unwrap().is_none());
    }
}

#[test]
fn padded_slots_keep_position_and_hide_unusable_payloads() {
    let scanner = Scanner::new(&TEST);
    let mut frames = vec![];
    let good = legacy(&format!("31|2|3|{SOL_MINT}"));
    let mut miss = good.clone();
    miss[20] ^= 1;
    for (i, b) in [miss, good, legacy("invalid"), vec![]].iter().enumerate() {
        frames.extend((i as u32).to_le_bytes());
        frames.extend((b.len() as u32).to_le_bytes());
        frames.extend(b);
    }
    let slots = scanner.scan_padded(&frames).unwrap();
    assert_eq!(slots.len(), 4);
    for (i, slot) in slots.iter().enumerate() {
        assert_eq!(slot.hit.index, i as u32);
        assert_eq!(slot.matched, i == 1);
        assert_eq!(slot.invalid_owned, i == 2);
        if i == 1 {
            assert_eq!(slot.hit.amount, 31);
        } else {
            assert_eq!(slot.hit.amount, 0);
            assert_eq!(slot.hit.prediction, 0);
            assert_eq!(slot.hit.mint, [0; 32]);
            assert_eq!(slot.hit.blinding, Fr::ZERO);
        }
    }
    assert_eq!(scanner.scan(&frames).err(), Some(Error::InvalidOwned(2)));
}
