//! Version 1. Canonical little-endian fields. See README for the wire format.
use super::*;

fn checksum(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for &b in bytes {
        hash = (hash ^ (b as u64)).wrapping_mul(0x100000001b3);
    }
    hash
}
fn length(mode: Mode, n: usize, w: usize) -> u64 {
    let mut size = 56 + n as u64 * 32;
    if mode == Mode::Full {
        for h in 1..DEPTH {
            size += width(n, h) as u64 * 32;
        }
    } else {
        size += 832 + w as u64 * 836;
    }
    size
}
fn fields(out: &mut Vec<u8>, values: &[Fr]) {
    for &x in values {
        out.extend_from_slice(&x.to_le_bytes());
    }
}

// Calls below follow an exact length check, except for the fixed header.
struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}
impl<'a> Reader<'a> {
    fn number(&mut self) -> usize {
        let mut buf = [0; 4];
        buf.copy_from_slice(&self.data[self.pos..self.pos + 4]);
        self.pos += 4;
        u32::from_le_bytes(buf) as usize
    }
    fn field(&mut self) -> Result<Fr, Error> {
        let mut buf = [0; 32];
        buf.copy_from_slice(&self.data[self.pos..self.pos + 32]);
        self.pos += 32;
        Fr::from_le_bytes(buf).ok_or(Error::Format)
    }
    fn row(&mut self, count: usize) -> Result<Vec<Fr>, Error> {
        let mut row = Vec::with_capacity(count);
        for _ in 0..count {
            row.push(self.field()?);
        }
        Ok(row)
    }
}

impl Tree {
    pub fn save(&self) -> Result<Vec<u8>, Error> {
        let w = self.watches.len();
        let size = length(self.mode, self.len(), w);
        if size > isize::MAX as u64 {
            return Err(Error::Capacity);
        }
        let mut out = Vec::with_capacity(size as usize);
        out.extend_from_slice(b"WISP");
        out.extend_from_slice(&[1, 26, (self.mode == Mode::Compact) as u8, 0]);
        out.extend_from_slice(&(self.len() as u32).to_le_bytes());
        out.extend_from_slice(&(w as u32).to_le_bytes());
        fields(&mut out, &[self.root]);
        fields(&mut out, &self.leaves);
        if self.mode == Mode::Full {
            if !self.is_empty() {
                for h in 0..DEPTH - 1 {
                    fields(&mut out, &self.rows[h]);
                }
            }
        } else {
            for h in 0..DEPTH {
                let x = if self.len() >> h & 1 == 1 {
                    self.frontier[h]
                } else {
                    Fr::ZERO
                };
                fields(&mut out, &[x]);
            }
            for watch in &self.watches {
                out.extend_from_slice(&(watch.index as u32).to_le_bytes());
                fields(&mut out, &watch.siblings);
            }
        }
        let sum = checksum(&out);
        out.extend_from_slice(&sum.to_le_bytes());
        Ok(out)
    }

    /// Trusted local cache only. The checksum detects accidental damage.
    pub fn load(data: &[u8]) -> Result<Self, Error> {
        if data.len() < 56 || &data[..6] != b"WISP\x01\x1a" || data[7] != 0 {
            return Err(Error::Format);
        }
        let mode = match data[6] {
            0 => Mode::Full,
            1 => Mode::Compact,
            _ => return Err(Error::Format),
        };
        let mut r = Reader { data, pos: 8 };
        let n = r.number();
        let w = r.number();
        if n > CAPACITY
            || w > n
            || (mode == Mode::Full && w != 0)
            || data.len() as u64 != length(mode, n, w)
        {
            return Err(Error::Format);
        }
        let end = data.len() - 8;
        if checksum(&data[..end]).to_le_bytes() != data[end..] {
            return Err(Error::Checksum);
        }
        let expected = r.field()?;
        let mut t = Tree::empty(mode, r.row(n)?, &[])?;
        if mode == Mode::Full {
            t.rows.reserve_exact(DEPTH);
            for h in 1..DEPTH {
                t.rows.push(r.row(width(n, h))?);
            }
            t.grow(0, DEPTH - 1, &[]);
        } else {
            let mut node = Fr::ZERO;
            for h in 0..DEPTH {
                let f = r.field()?;
                t.frontier[h] = f;
                if n >> h & 1 == 1 {
                    node = hash2(f, node);
                } else {
                    if f != Fr::ZERO {
                        return Err(Error::Format);
                    }
                    node = hash2(node, t.zeros[h]);
                }
            }
            // At capacity the sole completed subtree is the root itself.
            t.root = if n == CAPACITY { expected } else { node };
            let mut min = 0;
            t.watches.reserve_exact(w);
            for _ in 0..w {
                let index = r.number();
                if index < min || index >= n {
                    return Err(Error::Format);
                }
                min = index + 1;
                let mut siblings = [Fr::ZERO; DEPTH];
                for h in 0..DEPTH {
                    siblings[h] = r.field()?;
                }
                if !path(index, siblings).verify(t.leaves[index], expected) {
                    return Err(Error::Root);
                }
                t.watches.push(Watch { index, siblings });
            }
        }
        if t.root != expected {
            return Err(Error::Root);
        }
        Ok(t)
    }
}
