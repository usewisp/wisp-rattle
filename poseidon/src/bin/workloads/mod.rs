// Shared by the native and Wasm benchmark drivers.
use wisp_poseidon::{
    Fr,
    poseidon::{hash_decimal_into, hash2},
};

pub fn decimal_chain(n: u32, warmup: bool) -> String {
    let mut current = [0u8; 77];
    current[76] = b'1';
    let mut start = 76;
    let mut counter = [0u8; 10];
    for i in 0..n {
        let mut x = if warmup { 7 } else { i };
        let mut pos = 10;
        loop {
            pos -= 1;
            counter[pos] = b'0' + (x % 10) as u8;
            x /= 10;
            if x == 0 {
                break;
            }
        }
        let a = std::str::from_utf8(&current[start..]).unwrap();
        let b = std::str::from_utf8(&counter[pos..]).unwrap();
        let mut out = [0; 77];
        let digest = hash_decimal_into(&[a, b], &mut out).unwrap();
        start = 77 - digest.len();
        current = out;
    }
    String::from(std::str::from_utf8(&current[start..]).unwrap())
}

pub fn raw_chain(n: u32, warmup: bool) -> Fr {
    let mut a = Fr::ONE;
    for i in 0..n {
        a = hash2(a, Fr::from_u64(if warmup { 7 } else { i as u64 }));
    }
    a
}
