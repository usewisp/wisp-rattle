//! Single-instance Node harness. The host may access the exchange buffer
//! only between calls. Raw slots are canonical little-endian 32-byte values
//! except for the big-endian note secret and the original Solana mint bytes.
use std::cell::RefCell;
use wisp_poseidon::{Fr, note::*, poseidon};

#[path = "../../src/bin/workloads/mod.rs"]
mod workloads;

type Buffer = [u8; 1024];
thread_local! {
    static IO: RefCell<Buffer> = const { RefCell::new([0;1024]) };
    static LEAVES: RefCell<Vec<Fr>> = const { RefCell::new(Vec::new()) };
    static TREE: RefCell<Option<MerkleTree>> = const { RefCell::new(None) };
}

#[unsafe(no_mangle)]
pub extern "C" fn buffer() -> *mut u8 {
    IO.with(|io| io.as_ptr().cast())
}

fn bytes(io: &Buffer, i: usize) -> [u8; 32] {
    io[i * 32..i * 32 + 32].try_into().unwrap()
}
fn read(io: &Buffer, i: usize) -> Option<Fr> {
    Fr::from_le_bytes(bytes(io, i))
}
fn write(io: &mut Buffer, values: &[Fr]) {
    for (slot, value) in io.chunks_exact_mut(32).zip(values) {
        slot.copy_from_slice(&value.to_le_bytes());
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn hash_raw(n: usize) -> bool {
    IO.with_borrow_mut(|io| {
        if !(1..=4).contains(&n) {
            return false;
        }
        let mut fields = [Fr::ZERO; 4];
        for (i, x) in fields[..n].iter_mut().enumerate() {
            let Some(v) = Fr::from_le_bytes(bytes(io, i)) else {
                return false;
            };
            *x = v;
        }
        write(io, &[poseidon::hash(&fields[..n]).unwrap()]);
        true
    })
}

// Each text input occupies 128 bytes, length byte followed by ASCII.
// Return the length of the result at offset zero, or zero on rejection.
#[unsafe(no_mangle)]
pub extern "C" fn hash_decimal(n: usize) -> usize {
    IO.with_borrow_mut(|io| {
        if !(1..=4).contains(&n) {
            return 0;
        }
        let mut fields = [""; 4];
        for (i, s) in fields[..n].iter_mut().enumerate() {
            let pos = 128 * i;
            let len = io[pos] as usize;
            if len > 127 {
                return 0;
            }
            let Ok(text) = std::str::from_utf8(&io[pos + 1..pos + 1 + len]) else {
                return 0;
            };
            *s = text;
        }
        let mut out = [0; 77];
        let Some(text) = poseidon::hash_decimal_into(&fields[..n], &mut out) else {
            return 0;
        };
        io[..text.len()].copy_from_slice(text.as_bytes());
        text.len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn arithmetic() -> bool {
    IO.with_borrow_mut(|io| {
        let (Some(x), Some(y)) = (read(io, 0), read(io, 1)) else {
            return false;
        };
        write(
            io,
            &[
                x + y,
                x - y,
                x * y,
                x.pow([37, 0, 0, 0]),
                x,
                x * x.inverse().unwrap_or(Fr::ZERO),
            ],
        );
        true
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn note(index: u32) -> bool {
    IO.with_borrow_mut(|io| {
        let private = Fr::from_be_bytes_mod_order(bytes(io, 0));
        let public = public_key(private);
        let (Some(amount), Some(blinding)) = (read(io, 1), read(io, 2)) else {
            return false;
        };
        let utxo = Utxo {
            amount,
            blinding,
            mint: mint_field(bytes(io, 3)),
            index,
        };
        let c = utxo.commitment(public);
        let (sig, nf) = signature_and_nullifier(private, c, index);
        write(io, &[private, public, utxo.mint, c, sig, nf]);
        true
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn zeros() {
    IO.with_borrow_mut(|io| write(io, &zero_values()));
}

#[unsafe(no_mangle)]
pub extern "C" fn reset(count: usize) -> bool {
    TREE.set(None);
    LEAVES.with_borrow_mut(|v| {
        v.fill(Fr::ZERO);
        v.clear();
        count <= CAPACITY && v.try_reserve_exact(count).is_ok()
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn push_leaf() -> bool {
    LEAVES.with_borrow_mut(|v| {
        let Some(x) = IO.with_borrow(|io| read(io, 0)) else {
            return false;
        };
        if v.len() >= CAPACITY || v.try_reserve(1).is_err() {
            return false;
        }
        v.push(x);
        true
    })
}
#[unsafe(no_mangle)]
pub extern "C" fn build() -> bool {
    let Some(tree) = MerkleTree::new(LEAVES.take()) else {
        return false;
    };
    IO.with_borrow_mut(|io| write(io, &[tree.root()]));
    TREE.set(Some(tree));
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn path(index: usize) -> bool {
    TREE.with_borrow(|tree| {
        let Some(path) = tree.as_ref().and_then(|t| t.path(index)) else {
            return false;
        };
        IO.with_borrow_mut(|io| {
            write(io, &path.elements);
            io[832..858].copy_from_slice(&path.indices);
        });
        true
    })
}

// Slots 0..26 contain siblings, slot 26 contains direction bytes,
// and slots 27 and 28 contain the expected leaf and root.
#[unsafe(no_mangle)]
pub extern "C" fn verify() -> bool {
    IO.with_borrow(|io| {
        let mut elements = [Fr::ZERO; DEPTH];
        for i in 0..DEPTH {
            let Some(x) = read(io, i) else {
                return false;
            };
            elements[i] = x;
        }
        let mut indices = [0; DEPTH];
        indices.copy_from_slice(&io[832..858]);
        let path = MerklePath { elements, indices };
        let (Some(leaf), Some(root)) = (read(io, 27), read(io, 28)) else {
            return false;
        };
        path.verify(leaf, root)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn chain(n: u32, decimal: bool, warmup: bool) -> usize {
    let digest = if decimal {
        workloads::decimal_chain(n, warmup)
    } else {
        workloads::raw_chain(n, warmup).to_decimal()
    };
    IO.with_borrow_mut(|io| io[..digest.len()].copy_from_slice(digest.as_bytes()));
    digest.len()
}

// Reusable, in-place canonical slots. A batch can be larger than the
// fixed buffer above. Only the host writes between calls.
thread_local! {
    static BATCH: RefCell<Vec<[u8; 32]>> = const { RefCell::new(Vec::new()) };
    static ZEROS: [Fr; DEPTH + 1] = zero_values();
}

#[unsafe(no_mangle)]
pub extern "C" fn batch_buffer(fields: usize) -> *mut u8 {
    BATCH.with_borrow_mut(|slots| {
        let extra = fields.saturating_sub(slots.len());
        if fields > CAPACITY || slots.try_reserve_exact(extra).is_err() {
            return std::ptr::null_mut();
        }
        slots.resize(fields, [0; 32]);
        slots.as_mut_ptr().cast()
    })
}

// Read a pair before writing its parent. The output prefix never
// overwrites unread inputs. Discard the prefix on any rejection.
fn parents(fields: usize, level: usize) -> bool {
    BATCH.with_borrow_mut(|slots| {
        if fields > slots.len() {
            return false;
        }
        for i in 0..fields.div_ceil(2) {
            let Some(left) = Fr::from_le_bytes(slots[2 * i]) else {
                return false;
            };
            let right = if 2 * i + 1 < fields {
                let Some(x) = Fr::from_le_bytes(slots[2 * i + 1]) else {
                    return false;
                };
                x
            } else {
                ZEROS.with(|z| z[level])
            };
            slots[i] = poseidon::hash2(left, right).to_le_bytes();
        }
        true
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn hash_pairs(pairs: usize) -> bool {
    pairs <= CAPACITY / 2 && parents(2 * pairs, 0)
}

#[unsafe(no_mangle)]
pub extern "C" fn merkle_level(fields: usize, level: usize) -> bool {
    level < DEPTH && fields <= CAPACITY >> level && parents(fields, level)
}

#[unsafe(no_mangle)]
pub extern "C" fn clear() {
    reset(0);
    IO.with_borrow_mut(|io| io.fill(0));
    BATCH.with_borrow_mut(|v| {
        v.fill([0; 32]);
        v.clear();
    });
}
