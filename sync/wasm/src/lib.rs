// Single-owner instance. No host pointers are dereferenced by Rust.
use std::cell::RefCell;
use wisp_sync::{Error, Scanner, forest::Forest};
struct Session {
    bytes: Vec<u8>,
    scanner: Option<Scanner>,
    forest: Forest,
}
thread_local! {static STATE:RefCell<Session>=RefCell::new(Session{
    bytes:Vec::new(),scanner:None,forest:Forest::empty(0).unwrap()
});}
#[unsafe(no_mangle)]
pub extern "C" fn buffer(n: usize) -> *mut u8 {
    STATE.with_borrow_mut(|s| {
        s.bytes.resize(n, 0);
        s.bytes.as_mut_ptr()
    })
}
impl Session {
    fn run(&mut self, op: u32, a: usize, b: usize) -> Result<(), Error> {
        match op {
            0 => {
                self.scanner = Some(Scanner::new(
                    self.bytes[..].try_into().map_err(|_| Error::Frame)?,
                ));
                self.bytes.fill(0);
            }
            1 => {
                self.bytes = Forest::scan(
                    self.scanner.as_ref().ok_or(Error::Frame)?,
                    a,
                    b,
                    &self.bytes,
                )?
                .save()
            }
            2 => self.forest.append(&self.bytes, b)?,
            3 => self.bytes = self.forest.save(),
            4 => self.bytes = self.forest.finish()?,
            _ => return Err(Error::Frame),
        }
        Ok(())
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn run(op: u32, a: usize, b: usize) -> i32 {
    STATE.with_borrow_mut(|s| match s.run(op, a, b) {
        Ok(()) => s.bytes.len() as i32,
        Err(Error::Frame) => -1,
        Err(Error::InvalidIndex) => -2,
        Err(Error::InvalidOwned(_)) => -3,
        Err(Error::Evidence) => -4,
        Err(Error::Duplicate) => -5,
    })
}
