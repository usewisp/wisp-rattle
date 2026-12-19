// Additional signed Pippenger columns, stored in plane-major order.
// Only trusted caches tied to the same circuit, widths and plane count
// may be used. An encoding check does not authenticate precomputation.
use crate::{
    fq::Fq,
    g1::{Affine, Coordinate},
    g2::Fq2,
    zkey::ZKey,
};

fn shift<F: Coordinate>(points: &mut [Affine<F>], bits: usize) {
    // Montgomery batch inversion of the denominators 2*y.
    for block in points.chunks_mut(2048) {
        let mut prefix = vec![F::ONE; block.len()];
        for _ in 0..bits {
            let mut prod = F::ONE;
            for i in 0..block.len() {
                let y = block[i].y;
                if y != F::ZERO {
                    prefix[i] = prod;
                    prod = prod * (y + y);
                }
            }
            let mut inv = prod.inverse().unwrap();
            for i in (0..block.len()).rev() {
                let p = block[i];
                if p.y == F::ZERO {
                    block[i] = Affine::identity();
                    continue;
                }
                let xx = p.x.square();
                let m = (xx + xx + xx) * (inv * prefix[i]);
                inv = inv * (p.y + p.y);
                let x = m.square() - p.x - p.x;
                block[i] = Affine {
                    x,
                    y: m * (p.x - x) - p.y,
                };
            }
        }
    }
}

trait Cache: Coordinate {
    fn write(self, out: &mut Vec<u8>);
    fn read(bytes: &mut &[u8]) -> Option<Self>;
}
impl Cache for Fq {
    fn write(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_montgomery())
    }
    fn read(bytes: &mut &[u8]) -> Option<Self> {
        let (head, tail) = bytes.split_at_checked(32)?;
        *bytes = tail;
        Self::from_montgomery(head)
    }
}
impl Cache for Fq2 {
    fn write(self, out: &mut Vec<u8>) {
        self.0.write(out);
        self.1.write(out)
    }
    fn read(bytes: &mut &[u8]) -> Option<Self> {
        Some(Self(Fq::read(bytes)?, Fq::read(bytes)?))
    }
}

fn extend<F: Cache>(
    v: &mut Vec<Affine<F>>,
    planes: usize,
    width: usize,
    cache: &mut Option<&[u8]>,
) -> Option<()> {
    let n = v.len();
    v.try_reserve_exact(n.checked_mul(planes - 1)?).ok()?;
    let stride = (256 / width + 1).div_ceil(planes) * width;
    for _ in 1..planes {
        if let Some(bytes) = cache {
            for _ in 0..n {
                v.push(Affine {
                    x: F::read(bytes)?,
                    y: F::read(bytes)?,
                })
            }
        } else {
            let start = v.len();
            v.extend_from_within(start - n..);
            shift(&mut v[start..], stride);
        }
    }
    Some(())
}
fn save<F: Cache>(v: &[Affine<F>], planes: usize, out: &mut Vec<u8>) {
    for p in &v[v.len() / planes..] {
        p.x.write(out);
        p.y.write(out)
    }
}

impl ZKey {
    /// Consume a fresh key. Layout 1 is unshifted, 2 and 4 shift H,
    /// 12 and 14 also shift B2, 22 and 24 shift all five queries.
    pub fn prepare_tables(mut self, layout: usize, mut cache: Option<&[u8]>) -> Option<Self> {
        if self.planes != [1; 5] || !matches!(layout, 1 | 2 | 4 | 12 | 14 | 22 | 24) {
            return None;
        }
        let h = layout % 10;
        let b = if layout >= 10 { h } else { 1 };
        let rest = if layout >= 20 { h } else { 1 };
        extend(&mut self.h, h, 13, &mut cache)?;
        extend(&mut self.b2, b, 12, &mut cache)?;
        extend(&mut self.c, rest, 13, &mut cache)?;
        extend(&mut self.a, rest, 12, &mut cache)?;
        extend(&mut self.b1, rest, 12, &mut cache)?;
        if !cache.unwrap_or_default().is_empty() {
            return None;
        }
        self.planes = [h, b, rest, rest, rest];
        Some(self)
    }
    pub fn table_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        let [h, b, c, a, b1] = self.planes;
        save(&self.h, h, &mut out);
        save(&self.b2, b, &mut out);
        save(&self.c, c, &mut out);
        save(&self.a, a, &mut out);
        save(&self.b1, b1, &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::msm::Msm;
    fn compare<F: Cache + std::fmt::Debug>(g: Affine<F>) {
        let bases = [g, Affine::identity(), g, g, g];
        let scalars = [
            [u64::MAX; 4],
            [17; 4],
            [0; 4],
            [1, 0, 0, 0],
            [0, 0, 0, 1 << 63],
        ];
        let expected = Msm::new(&bases, &scalars).unwrap().evaluate().to_affine();
        for planes in [2, 4] {
            for width in [12, 13] {
                let mut v = bases.to_vec();
                extend(&mut v, planes, width, &mut None).unwrap();
                let mut bytes = Vec::new();
                save(&v, planes, &mut bytes);
                let mut cached = bases.to_vec();
                extend(&mut cached, planes, width, &mut Some(&bytes)).unwrap();
                assert_eq!(v, cached);
                let q = Msm::columns(&cached, &scalars, planes, width).unwrap();
                assert_eq!(q.evaluate().to_affine(), expected);
                let mut bad = bases.to_vec();
                assert!(extend(&mut bad, planes, width, &mut Some(&bytes[1..])).is_none());
            }
        }
    }
    #[test]
    fn carried_top_window_and_cache() {
        let p = Affine {
            x: Fq::ONE,
            y: Fq::from_u64(2),
        };
        compare(p);
        compare(Affine {
            x: Fq2(p.x, Fq::ZERO),
            y: Fq2(p.y, Fq::ZERO),
        });
    }
}
