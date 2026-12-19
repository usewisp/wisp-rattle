//! The money rules of WiSP's fee buyback: 30% of every fee buys $WiSP and burns it.
//! Rust-dialect twin of `lib.rt` (the contract-carrying version); both must give identical answers.

pub const SHARE_PCT: u64 = 30; // of every fee, to the buyback
pub const MAX_BUY: u64 = 1_000_000_000; // 1 SOL per buy
pub const MIN_BUY: u64 = 20_000_000; // 0.02 SOL
pub const IMPACT_BPS: u64 = 100; // at most 1% of the pool's SOL side
pub const SLIPPAGE_BPS: u64 = 100; // accept no less than 99% of the quote

/// The buyback's share of one fee. The treasury takes the rest.
pub fn buyback_share(fee: u64) -> u64 {
    fee * SHARE_PCT / 100
}

/// How much one buy may spend, in lamports. Zero means "do not buy".
pub fn buy_size(spendable: u64, pool_sol: u64) -> u64 {
    let capped = if spendable < MAX_BUY { spendable } else { MAX_BUY };
    let impact = pool_sol * IMPACT_BPS / 10_000;
    let size = if capped < impact { capped } else { impact };
    if size < MIN_BUY { 0 } else { size }
}

/// The fewest tokens a buy may accept for a quote.
pub fn minimum_out(quoted: u64) -> u64 {
    quoted * (10_000 - SLIPPAGE_BPS) / 10_000
}
