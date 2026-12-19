//! Depth-26, prefix-filled pool tree. All public indices are zero based.
#![forbid(unsafe_code)]
pub mod field;
mod params;
pub mod poseidon;
pub use field::Fr;
use poseidon::hash2;
mod parts;
mod snapshot;
pub use parts::{BLOCK, block};

pub const DEPTH: usize = 26;
pub const CAPACITY: usize = 67_108_864;
/// zeros[0] is the empty leaf. zeros[26] is the empty root.
pub fn zero_values() -> [Fr; DEPTH + 1] {
    let mut zeros = [Fr::ZERO; DEPTH + 1];
    for i in 0..DEPTH {
        zeros[i + 1] = hash2(zeros[i], zeros[i]);
    }
    zeros
}

/// Siblings and direction bits in leaf-to-root order. Bit 1 puts the
/// current node on the right. Non-binary path indices are invalid.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct MerklePath {
    pub elements: [Fr; DEPTH],
    pub indices: [u8; DEPTH],
}

impl MerklePath {
    pub fn root(&self, leaf: Fr) -> Option<Fr> {
        let mut value = leaf;
        for i in 0..DEPTH {
            value = match self.indices[i] {
                0 => hash2(value, self.elements[i]),
                1 => hash2(self.elements[i], value),
                _ => return None,
            };
        }
        Some(value)
    }

    pub fn verify(&self, leaf: Fr, root: Fr) -> bool {
        self.root(leaf) == Some(root)
    }
}

pub fn matches_root(root: Fr, history: &[Fr]) -> bool {
    for &candidate in history {
        if root == candidate {
            return true;
        }
    }
    false
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Full,
    Compact,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Capacity,
    Index,
    Format,
    Checksum,
    Root,
}

struct Watch {
    index: usize,
    siblings: [Fr; DEPTH],
}

pub struct Tree {
    mode: Mode,
    leaves: Vec<Fr>,
    // Each row holds only occupied nodes. Row 0 is the parents of leaves.
    rows: Vec<Vec<Fr>>,
    zeros: [Fr; DEPTH + 1],
    frontier: [Fr; DEPTH],
    root: Fr,
    watches: Vec<Watch>,
    order: Vec<u32>,
}

// Each run is independently sorted. Appending touches at most one old run.
// Compare Montgomery limbs directly. Numeric ordering is immaterial here.
const RUN: usize = 65536;

fn width(n: usize, h: usize) -> usize {
    (n + (1 << h) - 1) >> h
}

fn path(mut index: usize, elements: [Fr; DEPTH]) -> MerklePath {
    let mut indices = [0; DEPTH];
    for i in 0..DEPTH {
        indices[i] = (index & 1) as u8;
        index >>= 1;
    }
    MerklePath { indices, elements }
}

impl Tree {
    fn empty(mode: Mode, leaves: Vec<Fr>, watched: &[usize]) -> Result<Self, Error> {
        let n = leaves.len();
        if n > CAPACITY {
            return Err(Error::Capacity);
        }
        let zeros = zero_values();
        let mut t = Self {
            mode,
            leaves,
            rows: Vec::new(),
            zeros,
            frontier: [Fr::ZERO; DEPTH],
            root: zeros[DEPTH],
            watches: Vec::new(),
            order: Vec::new(),
        };
        t.add_watches(0, n, watched)?;
        t.index(0);
        Ok(t)
    }

    pub fn build(mode: Mode, leaves: Vec<Fr>, watched: &[usize]) -> Result<Self, Error> {
        let mut t = Self::empty(mode, leaves, watched)?;
        t.grow(0, 0, &[]);
        Ok(t)
    }

    pub fn len(&self) -> usize {
        self.leaves.len()
    }
    pub fn is_empty(&self) -> bool {
        self.leaves.is_empty()
    }
    pub fn mode(&self) -> Mode {
        self.mode
    }
    pub fn root(&self) -> Fr {
        self.root
    }
    pub fn leaf(&self, index: usize) -> Option<Fr> {
        self.leaves.get(index).copied()
    }

    fn index(&mut self, old: usize) {
        let n = self.len();
        self.order.reserve_exact(n - old);
        for i in old..n {
            self.order.push(i as u32);
        }
        let mut base = old / RUN * RUN;
        while base < n {
            let end = n.min(base + RUN);
            let leaves = &self.leaves;
            self.order[base..end].sort_unstable_by(|&a, &b| {
                let x = leaves[a as usize].0;
                let y = leaves[b as usize].0;
                if x == y { a.cmp(&b) } else { x.cmp(&y) }
            });
            base = end;
        }
    }

    /// First equal leaf, even with duplicates across runs.
    pub fn index_of(&self, value: Fr) -> Option<usize> {
        let mut base = 0;
        while base < self.len() {
            let end = self.len().min(base + RUN);
            let mut lo = base;
            let mut hi = end;
            while lo < hi {
                let mid = (lo + hi) / 2;
                if self.leaves[self.order[mid] as usize].0 < value.0 {
                    lo = mid + 1;
                } else {
                    hi = mid;
                }
            }
            if lo < end {
                let i = self.order[lo] as usize;
                if self.leaves[i] == value {
                    return Some(i);
                }
            }
            base = end;
        }
        None
    }

    fn add_watches(&mut self, old: usize, n: usize, indices: &[usize]) -> Result<(), Error> {
        let mut start = old;
        for &i in indices {
            if i < start || i >= n {
                return Err(Error::Index);
            }
            start = i + 1;
        }
        if self.mode == Mode::Compact {
            self.watches.reserve_exact(indices.len());
            for &index in indices {
                self.watches.push(Watch {
                    index,
                    siblings: [Fr::ZERO; DEPTH],
                });
            }
        }
        Ok(())
    }

    /// Optional headroom for repeated syncs. Reserving can move large buffers.
    /// The index sort and path updates themselves need no heap scratch.
    pub fn reserve_append(&mut self, extra: usize, new_watches: usize) -> Result<(), Error> {
        if extra > CAPACITY - self.len() || new_watches > extra {
            return Err(Error::Capacity);
        }
        let n = self.len() + extra;
        self.leaves.reserve_exact(extra);
        self.order.reserve_exact(extra);
        if self.mode == Mode::Compact {
            self.watches.reserve_exact(new_watches);
        } else {
            self.rows.reserve_exact(DEPTH - self.rows.len());
            for h in 0..DEPTH {
                if self.rows.len() == h {
                    self.rows.push(Vec::new());
                }
                let row = &mut self.rows[h];
                row.reserve_exact(width(n, h + 1) - row.len());
            }
        }
        Ok(())
    }

    /// New watches are strictly increasing absolute positions in this batch.
    pub fn append(&mut self, batch: &[Fr], watched: &[usize]) -> Result<(), Error> {
        let old = self.len();
        if batch.len() > CAPACITY - old {
            return Err(Error::Capacity);
        }
        self.add_watches(old, old + batch.len(), watched)?;
        if !batch.is_empty() {
            self.leaves.reserve_exact(batch.len());
            self.leaves.extend_from_slice(batch);
            self.index(old);
            self.grow(old, 0, &[]);
        }
        Ok(())
    }

    // For a parallel build, levels through 'base' are already computed.
    fn grow(&mut self, old: usize, base: usize, blocks: &[Fr]) {
        if self.is_empty() {
            return;
        }
        if self.mode == Mode::Compact {
            let input = if base == 0 { &self.leaves[..] } else { blocks };
            self.root = fold(
                input,
                base,
                self.leaves.len(),
                old,
                0,
                DEPTH,
                &self.zeros,
                &mut self.frontier,
                &mut self.watches,
            );
        } else {
            self.rows.reserve_exact(DEPTH - self.rows.len());
            for h in base..DEPTH {
                if self.rows.len() == h {
                    self.rows.push(Vec::new());
                }
                let (done, next) = self.rows.split_at_mut(h);
                let prev = if h == 0 { &self.leaves } else { &done[h - 1] };
                let row = &mut next[0];
                let count = width(prev.len(), 1);
                row.reserve_exact(count - row.len());
                row.truncate(old >> (h + 1));
                parents(prev, row, self.zeros[h]);
            }
            self.root = self.rows[DEPTH - 1][0];
        }
    }

    /// No hashing. Compact mode returns None for a leaf outside the watch set.
    pub fn cached_path(&self, index: usize) -> Option<MerklePath> {
        if index >= self.len() {
            return None;
        }
        if self.mode == Mode::Compact {
            for w in &self.watches {
                if w.index == index {
                    return Some(path(index, w.siblings));
                }
            }
            return None;
        }
        let mut siblings = [Fr::ZERO; DEPTH];
        for h in 0..DEPTH {
            let row = if h == 0 {
                &self.leaves
            } else {
                &self.rows[h - 1]
            };
            let i = (index >> h) ^ 1;
            siblings[h] = if i < row.len() { row[i] } else { self.zeros[h] };
        }
        Some(path(index, siblings))
    }

    /// An uncached compact path costs one traversal with a temporary frontier.
    pub fn path(&self, index: usize) -> Option<MerklePath> {
        if index >= self.len() {
            return None;
        }
        if let Some(p) = self.cached_path(index) {
            return Some(p);
        }
        let mut temp = [Watch {
            index,
            siblings: [Fr::ZERO; DEPTH],
        }];
        fold(
            &self.leaves,
            0,
            self.len(),
            0,
            0,
            DEPTH,
            &self.zeros,
            &mut [Fr::ZERO; DEPTH],
            &mut temp,
        );
        Some(path(index, temp[0].siblings))
    }

    /// Install a late watch. Supply all late watches together via build for a rescan.
    pub fn watch(&mut self, index: usize) -> Result<(), Error> {
        if index >= self.len() {
            return Err(Error::Index);
        }
        if self.cached_path(index).is_none() {
            let p = self.path(index).ok_or(Error::Index)?;
            let mut pos = 0;
            while pos < self.watches.len() && self.watches[pos].index < index {
                pos += 1;
            }
            self.watches.reserve_exact(1);
            self.watches.insert(
                pos,
                Watch {
                    index,
                    siblings: p.elements,
                },
            );
        }
        Ok(())
    }

    /// Object and owned buffer capacities, excluding allocator metadata.
    pub fn bytes(&self) -> u64 {
        let mut bytes = std::mem::size_of::<Self>() as u64
            + self.leaves.capacity() as u64 * 32
            + self.order.capacity() as u64 * 4
            + self.rows.capacity() as u64 * std::mem::size_of::<Vec<Fr>>() as u64
            + self.watches.capacity() as u64 * std::mem::size_of::<Watch>() as u64;
        for row in &self.rows {
            bytes += row.capacity() as u64 * 32;
        }
        bytes
    }
}

fn parents(prev: &[Fr], row: &mut Vec<Fr>, zero: Fr) {
    let mut i = 2 * row.len();
    while i < prev.len() {
        let right = if i + 1 < prev.len() {
            prev[i + 1]
        } else {
            zero
        };
        row.push(hash2(prev[i], right));
        i += 2;
    }
}

// Visit only subtrees intersecting [old,n). Any fully old child of a
// visited node is a left child in the binary decomposition of old.
// Traverse left first, consuming that frontier value before replacing it.
fn fold(
    input: &[Fr],
    base: usize,
    n: usize,
    old: usize,
    start: usize,
    h: usize,
    zeros: &[Fr; DEPTH + 1],
    frontier: &mut [Fr; DEPTH],
    watches: &mut [Watch],
) -> Fr {
    if start >= n {
        return zeros[h];
    }
    if start + (1 << h) <= old {
        return frontier[h];
    }
    if h == base {
        return input[start >> base];
    }
    let level = h - 1;
    let mid = start + (1 << level);
    let mut count = 0;
    while count < watches.len() && watches[count].index < mid {
        count += 1;
    }
    let (a, b) = watches.split_at_mut(count);
    let left = fold(input, base, n, old, start, level, zeros, frontier, a);
    let right = fold(input, base, n, old, mid, level, zeros, frontier, b);
    if mid <= n && n < start + (1 << h) {
        frontier[level] = left;
    }
    for w in a {
        w.siblings[level] = right;
    }
    for w in b {
        w.siblings[level] = left;
    }
    hash2(left, right)
}
