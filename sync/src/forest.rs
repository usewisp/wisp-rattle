//! Keep only complete aligned subtrees and paths for positive hits.
//! The same merge is used within a worker, across workers, and on restore.
use crate::{
    Error, Fr, Scanner,
    note::{CAPACITY, DEPTH, zero_values},
    poseidon::hash2,
};

#[derive(Clone)]
struct Watch {
    row: [u8; 149],
    path: Vec<Fr>,
}

#[derive(Clone)]
struct Block {
    height: usize,
    root: Fr,
    watches: Vec<Watch>,
}

#[derive(Clone)]
pub struct Forest {
    start: usize,
    end: usize,
    blocks: Vec<Block>,
}

fn take<const N: usize>(data: &mut &[u8]) -> Result<[u8; N], Error> {
    if data.len() < N {
        return Err(Error::Frame);
    }
    let (head, tail) = data.split_at(N);
    *data = tail;
    Ok(head.try_into().unwrap())
}

fn scalar(data: &mut &[u8]) -> Result<Fr, Error> {
    Fr::from_le_bytes(take(data)?).ok_or(Error::Frame)
}

impl Forest {
    pub fn empty(start: usize) -> Result<Self, Error> {
        if start > CAPACITY {
            return Err(Error::InvalidIndex);
        }
        Ok(Self {
            start,
            end: start,
            blocks: Vec::new(),
        })
    }

    pub fn end(&self) -> usize {
        self.end
    }

    // A right child completes its left sibling. An unpaired right child
    // at a worker boundary stays until the preceding forest is available.
    fn push(&mut self, mut block: Block) -> Result<(), Error> {
        let width = 1usize << block.height;
        if self.end % width != 0 || self.end + width > CAPACITY {
            return Err(Error::InvalidIndex);
        }
        self.end += width;
        while let Some(left) = self.blocks.last() {
            if left.height != block.height || self.end % (2usize << block.height) != 0 {
                break;
            }
            let mut left = self.blocks.pop().unwrap();
            for w in &mut left.watches {
                w.path.push(block.root);
            }
            for w in &mut block.watches {
                w.path.push(left.root);
            }
            left.watches.append(&mut block.watches);
            block = Block {
                root: hash2(left.root, block.root),
                height: block.height + 1,
                watches: left.watches,
            };
        }
        self.blocks.push(block);
        Ok(())
    }

    /// Wire rows are position, envelope length, public commitment, envelope.
    pub fn scan(scanner: &Scanner, from: usize, to: usize, mut data: &[u8]) -> Result<Self, Error> {
        let mut tree = Self::empty(from)?;
        if to < from || to > CAPACITY {
            return Err(Error::InvalidIndex);
        }
        for i in from..to {
            if u32::from_le_bytes(take(&mut data)?) as usize != i {
                return Err(Error::InvalidIndex);
            }
            let len = u32::from_le_bytes(take(&mut data)?) as usize;
            let root = scalar(&mut data)?;
            if len > 4096 || len > data.len() {
                return Err(Error::Frame);
            }
            let mut watches = Vec::new();
            if let Some(hit) = scanner.trial(i as u32, &data[..len])? {
                let mut encoded = Vec::new();
                let positive = hit.amount > 0;
                scanner.encode(&[hit], &mut encoded)?;
                if encoded[85..117] != root.to_le_bytes() {
                    return Err(Error::Evidence);
                }
                if positive {
                    watches.push(Watch {
                        row: encoded[..].try_into().unwrap(),
                        path: Vec::new(),
                    });
                }
            }
            tree.push(Block {
                height: 0,
                root,
                watches,
            })?;
            data = &data[len..];
        }
        if !data.is_empty() {
            return Err(Error::Frame);
        }
        Ok(tree)
    }

    /// Compact local serialization. Authenticate externally before restore.
    pub fn save(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(self.start as u32).to_le_bytes());
        out.extend_from_slice(&(self.end as u32).to_le_bytes());
        for b in &self.blocks {
            out.push(b.height as u8);
            out.extend_from_slice(&b.root.to_le_bytes());
            out.extend_from_slice(&(b.watches.len() as u32).to_le_bytes());
            for w in &b.watches {
                out.extend_from_slice(&w.row);
                for x in &w.path {
                    out.extend_from_slice(&x.to_le_bytes());
                }
            }
        }
        out
    }

    /// Consume a trusted worker fragment. Discard this instance after error.
    pub fn append(&mut self, mut data: &[u8], to: usize) -> Result<(), Error> {
        let start = u32::from_le_bytes(take(&mut data)?) as usize;
        let end = u32::from_le_bytes(take(&mut data)?) as usize;
        if self.end != start || end != to || end > CAPACITY {
            return Err(Error::InvalidIndex);
        }
        while !data.is_empty() {
            let h = take::<1>(&mut data)?[0] as usize;
            if h > DEPTH {
                return Err(Error::Frame);
            }
            let root = scalar(&mut data)?;
            let count = u32::from_le_bytes(take(&mut data)?);
            let mut watches = Vec::new();
            let mut next = self.end;
            for _ in 0..count {
                let row = take::<149>(&mut data)?;
                let index = u32::from_le_bytes(row[..4].try_into().unwrap()) as usize;
                if index < next || index >= self.end + (1usize << h) {
                    return Err(Error::InvalidIndex);
                }
                next = index + 1;
                let mut path = Vec::new();
                for _ in 0..h {
                    path.push(scalar(&mut data)?);
                }
                watches.push(Watch { row, path });
            }
            self.push(Block {
                height: h,
                root,
                watches,
            })?;
        }
        if self.end != end {
            return Err(Error::Frame);
        }
        Ok(())
    }

    /// Pad a copy, leaving the saved frontier appendable. Return root then
    /// verified 149-byte notes with 26 little-endian siblings each.
    pub fn finish(&self) -> Result<Vec<u8>, Error> {
        if self.start != 0 {
            return Err(Error::InvalidIndex);
        }
        let mut copy = self.clone();
        let zeros = zero_values();
        while copy.end < CAPACITY {
            let h = if copy.end == 0 {
                DEPTH
            } else {
                copy.end.trailing_zeros() as usize
            };
            copy.push(Block {
                height: h,
                root: zeros[h],
                watches: Vec::new(),
            })?;
        }
        let top = &copy.blocks[0];
        let mut out = top.root.to_le_bytes().to_vec();
        for i in 0..top.watches.len() {
            let w = &top.watches[i];
            for j in 0..i {
                if w.row[85..117] == top.watches[j].row[85..117] {
                    return Err(Error::Duplicate);
                }
            }
            let index = u32::from_le_bytes(w.row[..4].try_into().unwrap());
            let mut x = scalar(&mut &w.row[85..117])?;
            out.extend_from_slice(&w.row);
            for h in 0..DEPTH {
                let y = w.path[h];
                x = if (index >> h) & 1 == 0 {
                    hash2(x, y)
                } else {
                    hash2(y, x)
                };
                out.extend_from_slice(&y.to_le_bytes());
            }
            if x != top.root {
                return Err(Error::Evidence);
            }
        }
        Ok(out)
    }
}
