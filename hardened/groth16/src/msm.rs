use crate::g1::{Affine, Coordinate, Jacobian};

const WINDOWS: usize = 64;

/// Unsigned four-bit Straus MSM. Even zero and one use the entire schedule.
/// Only a single base's 16 multiples need to be live at once.
pub struct Msm<'a, F> {
    bases: &'a [Affine<F>],
    scalars: &'a [[u64; 4]],
}

impl<'a, F: Coordinate> Msm<'a, F> {
    pub fn new(bases: &'a [Affine<F>], scalars: &'a [[u64; 4]]) -> Option<Self> {
        (bases.len() == scalars.len()).then_some(Self { bases, scalars })
    }

    pub fn windows(&self) -> usize {
        WINDOWS
    }

    /// Independent worker operation. The sequential path shares precomputation.
    pub fn window_sum(&self, w: usize) -> Option<Jacobian<F>> {
        if w >= WINDOWS {
            return None;
        }
        let mut sum = Jacobian::identity();
        for i in 0..self.bases.len() {
            let table = self.bases[i].multiples();
            sum = sum + Jacobian::lookup(&table, self.scalars[i], w);
        }
        Some(sum)
    }

    pub fn combine(&self, sums: &[Jacobian<F>]) -> Result<Jacobian<F>, &'static str> {
        if sums.len() != WINDOWS {
            return Err("window count");
        }
        Ok(Self::fold(sums))
    }

    fn fold(sums: &[Jacobian<F>]) -> Jacobian<F> {
        let mut result = Jacobian::identity();
        for w in (0..sums.len()).rev() {
            for _ in 0..4 {
                result = result.double();
            }
            result = result + sums[w];
        }
        result
    }

    pub fn evaluate(&self) -> Jacobian<F> {
        let mut sums = [Jacobian::identity(); WINDOWS];
        for i in 0..self.bases.len() {
            let table = self.bases[i].multiples();
            for w in 0..WINDOWS {
                sums[w] = sums[w] + Jacobian::lookup(&table, self.scalars[i], w);
            }
        }
        let result = Self::fold(&sums);
        sums.fill(Jacobian::identity());
        std::hint::black_box(&sums);
        result
    }
}

pub fn msm<F: Coordinate>(bases: &[Affine<F>], scalars: &[[u64; 4]]) -> Option<Jacobian<F>> {
    Some(Msm::new(bases, scalars)?.evaluate())
}
