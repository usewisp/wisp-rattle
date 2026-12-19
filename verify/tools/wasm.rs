// Single-instance benchmark adapter, outside the Rattle library.
// The host writes only the requested bytes at the returned offset.
use std::cell::RefCell;
use wisp_verify::{PreparedKey, VerificationKey, verify};

#[derive(Default)]
struct State {
    key: Vec<u8>,
    signals: Vec<u8>,
    proof: Vec<u8>,
    parsed: Option<VerificationKey>,
    prepared: Option<PreparedKey>,
}
thread_local! {static STATE:RefCell<State>=RefCell::default();}

#[unsafe(no_mangle)]
pub extern "C" fn reserve(which: u32, len: usize) -> usize {
    STATE.with_borrow_mut(|state| {
        let v = match which {
            0 => {
                state.prepared = None;
                state.parsed = None;
                &mut state.key
            }
            1 => &mut state.signals,
            _ => &mut state.proof,
        };
        v.resize(len, 0);
        v.as_mut_ptr() as usize
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn parse() -> bool {
    STATE.with_borrow_mut(|s| {
        s.prepared = None;
        s.parsed = VerificationKey::parse(&s.key);
        s.parsed.is_some()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn check() -> bool {
    STATE.with_borrow(|s| match &s.parsed {
        Some(key) => verify(key, &s.signals, &s.proof),
        None => false,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn prepare() -> bool {
    STATE.with_borrow_mut(|s| {
        s.prepared = s.parsed.as_ref().map(VerificationKey::prepare);
        s.prepared.is_some()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn check_prepared() -> bool {
    STATE.with_borrow(|s| match &s.prepared {
        Some(key) => key.verify(&s.signals, &s.proof),
        None => false,
    })
}
