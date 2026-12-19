//! Independent aligned subtrees. Workers need no shared mutable state.
use super::*;

const HEIGHT: usize = 12;
pub const BLOCK: usize = 4096;

/// One nonempty aligned block, with block-relative sorted watches. Only
/// the last block may be short. Output is for Tree::assemble in block order.
pub fn block(mode: Mode, leaves: &[Fr], watched: &[usize]) -> Result<Vec<Fr>, Error> {
    let n = leaves.len();
    if n == 0 || n > BLOCK {
        return Err(Error::Capacity);
    }
    let mut zeros = [Fr::ZERO; DEPTH + 1];
    if n < BLOCK {
        for h in 1..HEIGHT {
            zeros[h] = hash2(zeros[h - 1], zeros[h - 1]);
        }
    }
    let mut out = Vec::new();
    if mode == Mode::Full {
        let mut row = Vec::new();
        let mut next = Vec::new();
        for h in 0..HEIGHT {
            let prev = if h == 0 { leaves } else { &row };
            next.clear();
            parents(prev, &mut next, zeros[h]);
            out.extend_from_slice(&next);
            std::mem::swap(&mut row, &mut next);
        }
    } else {
        let mut ws = Vec::new();
        let mut min = 0;
        for &index in watched {
            if index < min || index >= n {
                return Err(Error::Index);
            }
            min = index + 1;
            ws.push(Watch {
                index,
                siblings: [Fr::ZERO; DEPTH],
            });
        }
        let mut frontier = [Fr::ZERO; DEPTH];
        out.push(fold(
            leaves,
            0,
            n,
            0,
            0,
            HEIGHT,
            &zeros,
            &mut frontier,
            &mut ws,
        ));
        if n < BLOCK {
            out.extend_from_slice(&frontier[..HEIGHT]);
        }
        for w in ws {
            out.extend_from_slice(&w.siblings[..HEIGHT]);
        }
    }
    Ok(out)
}

fn take<'a>(data: &mut &'a [Fr], count: usize) -> Result<&'a [Fr], Error> {
    if data.len() < count {
        return Err(Error::Format);
    }
    let (a, b) = data.split_at(count);
    *data = b;
    Ok(a)
}

impl Tree {
    /// Merge trusted worker output. Structural checks do not authenticate workers.
    pub fn assemble(
        mode: Mode,
        leaves: Vec<Fr>,
        watched: &[usize],
        mut data: &[Fr],
    ) -> Result<Self, Error> {
        let mut t = Tree::empty(mode, leaves, watched)?;
        let n = t.len();
        if mode == Mode::Full {
            t.rows.reserve_exact(DEPTH);
            for h in 1..=HEIGHT {
                t.rows.push(Vec::with_capacity(width(n, h)));
            }
        }
        let mut roots = Vec::new();
        let mut w = 0;
        let mut start = 0;
        while start < n {
            let count = BLOCK.min(n - start);
            if mode == Mode::Full {
                for h in 1..=HEIGHT {
                    t.rows[h - 1].extend_from_slice(take(&mut data, width(count, h))?);
                }
            } else {
                roots.push(take(&mut data, 1)?[0]);
                if count < BLOCK {
                    t.frontier[..HEIGHT].copy_from_slice(take(&mut data, HEIGHT)?);
                }
                while w < t.watches.len() && t.watches[w].index < start + count {
                    t.watches[w].siblings[..HEIGHT].copy_from_slice(take(&mut data, HEIGHT)?);
                    w += 1;
                }
            }
            start += count;
        }
        if !data.is_empty() {
            return Err(Error::Format);
        }
        t.grow(0, HEIGHT, &roots);
        Ok(t)
    }
}

impl Tree {
    /// Finish a full tree from trusted, occupied levels 1..=rows.len().
    /// Each partial level includes its zero-padded rightmost parent.
    pub fn from_levels(leaves: Vec<Fr>, rows: Vec<Vec<Fr>>) -> Result<Self, Error> {
        if rows.len() > DEPTH || leaves.len() > CAPACITY {
            return Err(Error::Capacity);
        }
        let h = rows.len();
        for j in 0..h {
            if rows[j].len() != width(leaves.len(), j + 1) {
                return Err(Error::Format);
            }
        }
        let mut t = Tree::empty(Mode::Full, leaves, &[])?;
        t.rows = rows;
        t.grow(0, h, &[]);
        Ok(t)
    }
}
