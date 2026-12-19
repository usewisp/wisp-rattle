// Benchmark-only counting adapter. Always forward the original pointer
// and layout to System. Counter values are deltas for one quiet interval.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct Meter;
#[global_allocator]
static ALLOCATOR: Meter = Meter;
static ALLOCS: AtomicUsize = AtomicUsize::new(0);
static GROWS: AtomicUsize = AtomicUsize::new(0);
static REQUESTED: AtomicUsize = AtomicUsize::new(0);
pub fn read() -> [usize; 3] {
    [
        ALLOCS.load(Relaxed),
        GROWS.load(Relaxed),
        REQUESTED.load(Relaxed),
    ]
}

unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Relaxed);
        REQUESTED.fetch_add(layout.size(), Relaxed);
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, p: *mut u8, layout: Layout) {
        unsafe { System.dealloc(p, layout) }
    }
    unsafe fn realloc(&self, p: *mut u8, layout: Layout, n: usize) -> *mut u8 {
        GROWS.fetch_add(1, Relaxed);
        REQUESTED.fetch_add(n, Relaxed);
        unsafe { System.realloc(p, layout, n) }
    }
}
