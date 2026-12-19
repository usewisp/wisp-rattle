//! Stable Rust host adapter. Single owner, no shared memory.
//! The host borrows the buffer only between calls.
use std::cell::RefCell;
use wisp_tree::{BLOCK, CAPACITY, DEPTH, Fr, MerklePath, Mode, Tree, block};

thread_local! {
    static IO:RefCell<Vec<u8>>=const {RefCell::new(Vec::new())};
    static TREE:RefCell<Option<Tree>>=const {RefCell::new(None)};
    static PREFIX:RefCell<Vec<Fr>>=const {RefCell::new(Vec::new())};
}

#[unsafe(no_mangle)]
pub extern "C" fn buffer(size: usize) -> *mut u8 {
    IO.with_borrow_mut(|b| {
        if size > isize::MAX as usize {
            return std::ptr::null_mut();
        }
        if size > b.len() && b.try_reserve_exact(size - b.len()).is_err() {
            return std::ptr::null_mut();
        }
        b.resize(size, 0);
        b.as_mut_ptr()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn bytes() -> u32 {
    TREE.with_borrow(|t| t.as_ref().map_or(0, |t| t.bytes() as u32))
}
fn fields(b: &[u8]) -> Option<Vec<Fr>> {
    if b.len() % 32 != 0 {
        return None;
    }
    let mut out = Vec::with_capacity(b.len() / 32);
    for x in b.chunks_exact(32) {
        out.push(Fr::from_le_bytes(x.try_into().ok()?)?);
    }
    Some(out)
}
fn encode(b: &mut Vec<u8>, row: &[Fr]) {
    for x in row {
        b.extend_from_slice(&x.to_le_bytes());
    }
}
fn action(
    b: &mut Vec<u8>,
    slot: &mut Option<Tree>,
    op: u32,
    compact: bool,
    n: usize,
    w: usize,
) -> Option<usize> {
    let m = if compact { Mode::Compact } else { Mode::Full };
    match op {
        0..=3 | 13 => {
            let start = if op == 13 { 0 } else { n as u64 * 32 };
            if n > CAPACITY || w > n || start + w as u64 * 4 > b.len() as u64 {
                return None;
            }
            let start = start as usize;
            let leaves = if op == 13 {
                let v = PREFIX.with_borrow_mut(std::mem::take);
                if v.len() != n {
                    return None;
                }
                v
            } else {
                fields(&b[..start])?
            };
            let mut watch = Vec::with_capacity(w);
            let end = start + w * 4;
            for x in b[start..end].chunks_exact(4) {
                let i = u32::from_le_bytes(x.try_into().ok()?) as usize;
                if i >= n || watch.last().is_some_and(|&last| last >= i) {
                    return None;
                }
                watch.push(i);
            }
            if op != 2 && op != 13 && b.len() != end {
                return None;
            }
            match op {
                0 => *slot = Some(Tree::build(m, leaves, &watch).ok()?),
                1 => {
                    b.clear();
                    let mut pos = 0;
                    for (j, chunk) in leaves.chunks(BLOCK).enumerate() {
                        let mut local = vec![];
                        while pos < w && watch[pos] / BLOCK == j {
                            local.push(watch[pos] % BLOCK);
                            pos += 1;
                        }
                        encode(b, &block(m, chunk, &local).ok()?);
                    }
                    return Some(b.len());
                }
                2 | 13 => {
                    *slot = Some(Tree::assemble(m, leaves, &watch, &fields(&b[end..])?).ok()?)
                }
                _ => {
                    let t = slot.as_mut()?;
                    for i in &mut watch {
                        *i += t.len();
                    }
                    t.append(&leaves, &watch).ok()?;
                }
            }
        }
        4 => {
            *b = slot.as_ref()?.save().ok()?;
            return Some(b.len());
        }
        5 => *slot = Some(Tree::load(b).ok()?),
        6 => {
            let t = slot.as_ref()?;
            let p = t.cached_path(n)?;
            b.clear();
            encode(b, &p.elements);
            b.extend_from_slice(&p.indices);
            return Some(b.len());
        }
        7 => {
            let leaf = Fr::from_le_bytes(b.as_slice().try_into().ok()?)?;
            return Some(slot.as_ref()?.index_of(leaf)? + 1);
        }
        8 => {
            let t = slot.as_ref()?;
            let leaf = t.leaf(n)?;
            if b.len() != DEPTH * 33 {
                return None;
            }
            let p = MerklePath {
                elements: fields(&b[..DEPTH * 32])?.try_into().ok()?,
                indices: b[DEPTH * 32..].try_into().ok()?,
            };
            return Some(p.verify(leaf, t.root()) as usize);
        }
        9 => {
            PREFIX.with_borrow_mut(|v| *v = vec![]);
            *slot = None;
            *b = vec![];
            return Some(1);
        }
        10 => slot.as_mut()?.watch(n).ok()?,
        14 => slot.as_mut()?.reserve_append(n, w).ok()?,
        11 => {
            return PREFIX.with_borrow_mut(|v| {
                if n > CAPACITY {
                    return None;
                }
                *v = Vec::new();
                v.try_reserve_exact(n).ok()?;
                Some(1)
            });
        }
        12 => {
            return PREFIX.with_borrow_mut(|v| {
                if b.len() > 32 * BLOCK || b.len() / 32 > v.capacity() - v.len() {
                    return None;
                }
                v.extend(fields(b)?);
                Some(1)
            });
        }
        _ => return None,
    }
    let root = slot.as_ref()?.root();
    *b = root.to_le_bytes().to_vec();
    Some(32)
}
#[unsafe(no_mangle)]
pub extern "C" fn run(op: u32, compact: bool, n: usize, w: usize) -> usize {
    IO.with_borrow_mut(|b| TREE.with_borrow_mut(|t| action(b, t, op, compact, n, w).unwrap_or(0)))
}

#[cfg(feature = "measure-alloc")]
#[path = "../../tools/meter.rs"]
mod meter;
#[cfg(feature = "measure-alloc")]
#[unsafe(no_mangle)]
pub extern "C" fn counter(i: usize) -> usize {
    meter::read().get(i).copied().unwrap_or(0)
}
