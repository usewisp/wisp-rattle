use buyback::{buy_size, buyback_share, minimum_out};

fn next(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn main() {
    let n: u64 = 100_000_000;
    let mut s: u64 = 0x9E3779B97F4A7C15;
    let mut sum: u64 = 0;
    let mut i = 0;
    while i < n {
        let fee = next(&mut s) >> 14;
        let spendable = next(&mut s) >> 30;
        let pool = next(&mut s) >> 20;
        let quoted = next(&mut s) >> 14;
        sum = sum.wrapping_add(buyback_share(fee)).wrapping_add(buy_size(spendable, pool)).wrapping_add(minimum_out(quoted));
        i += 1;
    }
    println!("{}", sum);
}
