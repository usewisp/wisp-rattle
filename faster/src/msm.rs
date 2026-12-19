use crate::g1::{Affine, Coordinate, Jacobian};

// Read a little-endian digit, including windows crossing a limb boundary.
fn digit(k: [u64; 4], bit: usize, width: usize) -> usize {
    let i = bit / 64;
    let shift = bit % 64;
    let mut x = k[i] >> shift;
    if shift + width > 64 && i < 3 {
        x |= k[i + 1] << (64 - shift);
    }
    x as usize & ((1 << width) - 1)
}

fn window(n: usize) -> usize {
    match n {
        0..=31 => 3,
        32..=255 => 5,
        256..=1023 => 7,
        1024..=4095 => 9,
        4096..=8191 => 10,
        8192..=16383 => 11,
        16384..=65535 => 12,
        _ => 13,
    }
}

/// A filtered table, shared read-only by all window computations.
pub struct Msm<'a, F> {
    bases: &'a [Affine<F>],
    scalars: &'a [[u64; 4]],
    active: Vec<usize>,
    ones: Jacobian<F>,
    width: usize,
    rounds: usize,
    planes: usize,
}

impl<'a, F: Coordinate> Msm<'a, F> {
    pub fn new(bases: &'a [Affine<F>], scalars: &'a [[u64; 4]]) -> Option<Self> {
        Self::columns(bases, scalars, 1, 0)
    }
    pub(crate) fn columns(
        bases: &'a [Affine<F>],
        scalars: &'a [[u64; 4]],
        planes: usize,
        width: usize,
    ) -> Option<Self> {
        if bases.len() != scalars.len().checked_mul(planes)? {
            return None;
        }
        let mut active = Vec::with_capacity(bases.len());
        let mut ones = Jacobian::identity();
        for i in 0..scalars.len() {
            if bases[i].is_identity() || scalars[i] == [0; 4] {
                continue;
            }
            if scalars[i] == [1, 0, 0, 0] {
                ones = ones.add_mixed(bases[i])
            } else {
                for j in 0..planes {
                    active.push(i + j * scalars.len())
                }
            }
        }
        let width = if planes == 1 {
            window(active.len())
        } else {
            width
        };
        Some(Self {
            bases,
            scalars,
            active,
            ones,
            width,
            planes,
            rounds: (256 / width + 1).div_ceil(planes),
        })
    }
    pub fn windows(&self) -> usize {
        if self.active.is_empty() {
            0
        } else {
            self.rounds
        }
    }

    fn signed(&self, i: usize, bit: usize) -> (usize, bool) {
        let (i, bit) = if self.planes == 1 {
            (i, bit)
        } else {
            let n = self.scalars.len();
            (i % n, bit + (i / n) * self.rounds * self.width)
        };
        if bit > 256 {
            return (0, false);
        }
        let k = self.scalars[i];
        let half = 1usize << (self.width - 1);
        let raw = if bit == 256 {
            0
        } else {
            digit(k, bit, self.width)
        };
        let carry = if bit == 0 { 0 } else { digit(k, bit - 1, 1) };
        if raw >= half {
            (2 * half - raw - carry, true)
        } else {
            (raw + carry, false)
        }
    }

    pub fn window_sum(&self, w: usize) -> Jacobian<F> {
        assert!(w < self.windows());
        let bit = w * self.width;
        let n = (1usize << (self.width - 1)) + 1;
        let mut buckets = vec![Jacobian::identity(); n];
        if self.width >= 10 {
            self.batch(bit, &mut buckets);
        } else {
            for &i in &self.active {
                let (d, neg) = self.signed(i, bit);
                if d != 0 {
                    let mut p = self.bases[i];
                    if neg {
                        p.y = -p.y
                    }
                    buckets[d] = buckets[d].add_mixed(p);
                }
            }
        }
        let mut result = Jacobian::identity();
        let mut suffix = Jacobian::identity();
        for i in (1..n).rev() {
            let b = buckets[i];
            suffix = if b.z == F::ONE {
                suffix.add_mixed(Affine { x: b.x, y: b.y })
            } else {
                suffix + b
            };
            result = result + suffix;
        }
        result
    }

    fn batch(&self, bit: usize, out: &mut [Jacobian<F>]) {
        let n = out.len();
        // Linked lists of signed indices. The scalar slice takes 32 bytes per
        // element, so doubling its index leaves room for a sign and sentinel.
        let mut head = vec![usize::MAX; n];
        let mut next = vec![usize::MAX; self.bases.len()];
        for &i in &self.active {
            let (d, neg) = self.signed(i, bit);
            if d != 0 {
                next[i] = head[d];
                head[d] = 2 * i + neg as usize;
            }
        }
        let mut sums = vec![Affine::identity(); n];
        let mut live = Vec::with_capacity(n);
        let mut bucket = 1;
        while bucket < n {
            if head[bucket] != usize::MAX {
                live.push(bucket);
            }
            bucket += 1;
        }
        // At most one addition per bucket per round. Invert the product
        // once, then walk the prefixes backwards to recover each slope.
        let mut pending = Vec::with_capacity(n);
        while live.len() >= 128 {
            let mut product = F::ONE;
            let mut count = 0;
            for j in 0..live.len() {
                let d = live[j];
                let id = head[d];
                head[d] = next[id / 2];
                if head[d] != usize::MAX {
                    live[count] = d;
                    count += 1;
                }
                let mut q = self.bases[id / 2];
                if id & 1 != 0 {
                    q.y = -q.y;
                }
                let p = sums[d];
                if p.is_identity() {
                    sums[d] = q;
                    continue;
                }
                let (dx, dy) = if p.x == q.x {
                    if p.y != q.y || p.y == F::ZERO {
                        sums[d] = Affine::identity();
                        continue;
                    }
                    let xx = p.x.square();
                    (p.y + p.y, xx + xx + xx)
                } else {
                    (q.x - p.x, q.y - p.y)
                };
                pending.push((d, product, dx, dy, q.x));
                product = product * dx;
            }
            live.truncate(count);
            if pending.is_empty() {
                continue;
            }
            let mut inv = product.inverse().unwrap();
            while let Some((d, prefix, dx, dy, qx)) = pending.pop() {
                let slope = dy * (prefix * inv);
                inv = inv * dx;
                let p = sums[d];
                let x = slope.square() - p.x - qx;
                sums[d] = Affine {
                    x,
                    y: slope.times_difference(p.x, x) - p.y,
                };
            }
        }
        // Sparse tails and heavily skewed windows do not amortize an inversion.
        for d in 1..n {
            let mut acc = sums[d].jacobian();
            let mut id = head[d];
            while id != usize::MAX {
                let mut q = self.bases[id / 2];
                if id & 1 != 0 {
                    q.y = -q.y
                }
                acc = acc.add_mixed(q);
                id = next[id / 2];
            }
            out[d] = acc;
        }
    }

    pub fn combine(&self, sums: &[Jacobian<F>]) -> Jacobian<F> {
        assert_eq!(sums.len(), self.windows());
        let mut result = Jacobian::identity();
        for w in (0..sums.len()).rev() {
            for _ in 0..self.width {
                result = result.double()
            }
            result = result + sums[w];
        }
        result + self.ones
    }
    pub fn evaluate(&self) -> Jacobian<F> {
        let mut sums = Vec::new();
        for w in 0..self.windows() {
            sums.push(self.window_sum(w));
        }
        self.combine(&sums)
    }
}

/// Signed Pippenger. Scalars are ordinary little-endian integers.
pub fn msm<F: Coordinate>(bases: &[Affine<F>], scalars: &[[u64; 4]]) -> Option<Jacobian<F>> {
    Some(Msm::new(bases, scalars)?.evaluate())
}
impl<F: Coordinate> Msm<'_, F> {
    pub(crate) fn short(mut self) -> Jacobian<F> {
        self.rounds = 127 / self.width + 1;
        self.evaluate()
    }
}
