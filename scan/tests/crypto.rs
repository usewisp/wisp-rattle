use wisp_scan::{
    aes::{Aes, Gcm},
    digest::*,
};
fn hex(s: &str) -> Vec<u8> {
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
#[test]
fn standard() {
    assert_eq!(
        sha256(b"abc").as_slice(),
        hex("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    );
    assert_eq!(
        keccak256(b"").as_slice(),
        hex("c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470")
    );
    assert_eq!(
        Hmac::new(&[0x0b; 20]).tag(b"Hi There").as_slice(),
        hex("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7")
    );
    let input = hex("00112233445566778899aabbccddeeff").try_into().unwrap();
    for (size, out) in [
        (16, "69c4e0d86a7b0430d8cdb78070b4c55a"),
        (32, "8ea2b7ca516745bfeafc49904b496089"),
    ] {
        assert_eq!(
            Aes::new(&(0..size).collect::<Vec<u8>>())
                .unwrap()
                .block(input)
                .as_slice(),
            hex(out)
        );
    }
    let mut data = hex("6bc1bee22e409f96e93d7e117393172a");
    Aes::new(&hex("2b7e151628aed2a6abf7158809cf4f3c"))
        .unwrap()
        .ctr(
            hex("f0f1f2f3f4f5f6f7f8f9fafbfcfdfeff").try_into().unwrap(),
            &mut data,
        );
    assert_eq!(data, hex("874d6191b620e3261bef6864990db6ce"));
    let mut data = hex("cea7403d4d606b6e074ec5d3baf39d18");
    assert!(Gcm::new(&[0; 32]).open(
        [0; 12],
        hex("d0d1c8a799996bf0265b98b5d48ab919").try_into().unwrap(),
        &mut data
    ));
    assert_eq!(data, [0; 16]);
}
#[test]
fn random_node_vectors() {
    let output = std::process::Command::new("node")
        .arg("tools/vectors.mjs")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let lines = std::str::from_utf8(&output.stdout).unwrap();
    assert_eq!(lines.lines().count(), 4096);
    for line in lines.lines() {
        let f: Vec<_> = line.split(',').map(hex).collect();
        let (key, iv, msg) = (&f[0], f[1].as_slice().try_into().unwrap(), &f[2]);
        assert_eq!(sha256(msg).as_slice(), f[4]);
        assert_eq!(keccak256(msg).as_slice(), f[5]);
        assert_eq!(Hmac::new(&f[3]).tag(msg).as_slice(), f[6]);
        let sig = &f[13];
        assert_eq!(Hmac::new(&sig[16..31]).tag_iv(iv, msg).as_slice(), f[12]);
        assert_eq!(sha256(&sig[..31]).as_slice(), f[14]);
        let viewing = keccak256(sig);
        assert_eq!(viewing.as_slice(), f[15]);
        assert_eq!(keccak256(&viewing).as_slice(), f[16]);
        let a = Aes::new(&key[..16]).unwrap();
        assert_eq!(a.block(iv).as_slice(), f[7]);
        assert_eq!(Aes::new(key).unwrap().block(iv).as_slice(), f[8]);
        let mut p = f[9].clone();
        a.ctr(iv, &mut p);
        assert_eq!(&p, msg);
        let g = Gcm::new(key.as_slice().try_into().unwrap());
        let nonce = iv[..12].try_into().unwrap();
        let mut tag: [u8; 16] = f[11].as_slice().try_into().unwrap();
        let mut data = f[10].clone();
        tag[0] ^= 1;
        assert!(!g.open(nonce, tag, &mut data));
        assert_eq!(data, f[10]);
        tag[0] ^= 1;
        assert!(g.open(nonce, tag, &mut data));
        assert_eq!(&data, msg);
    }
}
