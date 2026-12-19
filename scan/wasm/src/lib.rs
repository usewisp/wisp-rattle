//! Host copies input between calls only. Each worker owns an instance.
use std::cell::RefCell;
use wisp_scan::{Hit, Scanner};
#[derive(Default)]
struct Session {
    input: Vec<u8>,
    scanner: Option<Scanner>,
    hits: Vec<Hit>,
    output: Vec<u8>,
}
thread_local! {static SESSION:RefCell<Session>=RefCell::new(Session::default());}

#[unsafe(no_mangle)]
pub extern "C" fn buffer(n: usize) -> *mut u8 {
    SESSION.with_borrow_mut(|s| {
        s.input.resize(n, 0);
        s.input.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn init() -> bool {
    SESSION.with_borrow_mut(|s| {
        *s = if s.input.len() == 64 {
            let scanner = Scanner::new(s.input[..].try_into().unwrap());
            s.input.fill(0);
            Session {
                scanner: Some(scanner),
                ..Session::default()
            }
        } else {
            Session::default()
        };
        s.scanner.is_some()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn scan() -> i32 {
    SESSION.with_borrow_mut(|s| {
        s.output.clear();
        s.hits.clear();
        let Some(scanner) = &s.scanner else { return -1 };
        match scanner.scan(&s.input) {
            Ok(h) => {
                s.hits = h;
                s.hits.len() as i32
            }
            Err(wisp_scan::Error::InvalidOwned(i)) => -2 - i as i32,
            Err(_) => -1,
        }
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn finish() -> i32 {
    SESSION.with_borrow_mut(|s| {
        let Some(scanner) = &s.scanner else { return -1 };
        if scanner.encode(&s.hits, &mut s.output).is_err() {
            return -1;
        }
        s.output.len() as i32
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn results() -> *const u8 {
    SESSION.with_borrow(|s| s.output.as_ptr())
}
// Optional hybrid setup, before init. Caller replaces input with
// the signature again for the ordinary scan session.
#[unsafe(no_mangle)]
pub extern "C" fn derive() -> *const u8 {
    SESSION.with_borrow_mut(|s| {
        assert_eq!(s.input.len(), 64);
        let material = wisp_scan::digest::keccak256(&s.input);
        s.input.fill(0);
        s.input[..32].copy_from_slice(&material);
        s.input.as_ptr()
    })
}
