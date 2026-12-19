// Driver for trusted test frames from tools/fixtures.cjs.
use std::{fs, time::Instant};
use wisp_verify::{BatchItem, VerificationKey, verify, verify_batch};

fn read_u32(data: &[u8], pos: &mut usize) -> usize {
    let mut x = [0; 4];
    x.copy_from_slice(&data[*pos..*pos + 4]);
    *pos += 4;
    u32::from_le_bytes(x) as usize
}
fn read<'a>(data: &'a [u8], pos: &mut usize) -> &'a [u8] {
    let n = read_u32(data, pos);
    *pos += n;
    &data[*pos - n..*pos]
}

fn main() {
    let data = fs::read("/dev/stdin").unwrap();
    let mut pos = 0;
    let count = read_u32(&data, &mut pos);
    let mut correct = 0;
    let mut positive = 0;
    let mut batches = 0;
    print!("{{\"samples_ns\":[");
    for i in 0..count {
        let key = read(&data, &mut pos);
        let vk = VerificationKey::parse(key).unwrap();
        let prepared = vk.prepare();
        let n = read_u32(&data, &mut pos);
        let mut valid = Vec::new();
        let mut invalid = Vec::new();
        for j in 0..n {
            let signals = read(&data, &mut pos);
            let proof = read(&data, &mut pos);
            let expected = read_u32(&data, &mut pos) == 1;
            let ok = verify(&vk, signals, proof);
            assert_eq!(ok, expected);
            assert_eq!(prepared.verify(signals, proof), expected);
            correct += 1;
            // Deterministic weights only for testing.
            let item = BatchItem {
                signals,
                proof,
                weight: u128::MAX - (j as u128),
            };
            if ok {
                positive += 1;
                valid.push(item);
            } else {
                invalid.push(item);
            }
        }
        while valid.len() < 4 {
            valid.push(BatchItem {
                signals: valid[0].signals,
                proof: valid[0].proof,
                weight: valid.len() as u128 + 1,
            });
        }
        let signals = valid[0].signals;
        let proof = valid[0].proof;
        assert!(verify_batch(&vk, &valid));
        batches += 1;
        // Include each failure type among valid statements.
        valid.truncate(4);
        for item in invalid.into_iter().take(20) {
            valid.push(item);
            assert!(!verify_batch(&vk, &valid));
            valid.pop();
            batches += 1;
        }
        if i != 0 {
            print!(",");
        }
        print!("{{\"signals\":{},\"runs\":[", signals.len() / 32);
        for j in 0..5 {
            let t = Instant::now();
            let parsed = VerificationKey::parse(key).unwrap();
            let parse = t.elapsed().as_nanos();
            let t = Instant::now();
            let ok = verify(&parsed, signals, proof);
            let plain = t.elapsed().as_nanos();
            assert!(ok);
            let t = Instant::now();
            let cached = parsed.prepare();
            let prepare = t.elapsed().as_nanos();
            let t = Instant::now();
            let ok = cached.verify(signals, proof);
            let fast = t.elapsed().as_nanos();
            assert!(ok);
            let t = Instant::now();
            let ok = verify_batch(&parsed, &valid[..4]);
            let batch = t.elapsed().as_nanos();
            assert!(ok);
            if j != 0 {
                print!(",");
            }
            print!("[{},{},{},{},{}]", parse, plain, prepare, fast, batch);
        }
        print!("]}}");
    }
    assert_eq!(data.len(), pos);
    println!(
        "],\"correct\":{},\"accepted\":{},\"batches\":{}}}",
        correct, positive, batches
    );
}
