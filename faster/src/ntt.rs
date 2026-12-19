use crate::fr::Fr;

fn root(log: u32) -> Fr {
    // The exponent for the maximal root is (r-1)/2^28.
    let mut w = Fr::from_u64(5).pow([
        0x9b9709143e1f593f,
        0x181585d2833e8487,
        0x131a029b85045b68,
        0x000000030644e72e,
    ]);
    for _ in log..28 {
        w = w.square();
    }
    w
}

fn power(n: usize) -> Result<u32, &'static str> {
    if !n.is_power_of_two() || n > 1 << 28 {
        return Err("unsupported FFT size");
    }
    Ok(n.trailing_zeros())
}

pub fn fft(a: &mut [Fr], inverse: bool) -> Result<(), &'static str> {
    let n = a.len();
    let log = power(n)?;
    if n == 1 {
        return Ok(());
    }
    let mut w = root(log);
    if inverse {
        w = w.inverse().ok_or("invalid root")?;
    }
    let mut twiddles = vec![Fr::ONE; n / 2];
    for i in 1..n / 2 {
        twiddles[i] = twiddles[i - 1] * w;
    }
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - log);
        if j > i {
            a.swap(i, j);
        }
    }
    let mut half = 1;
    while half < n {
        let stride = n / (2 * half);
        let mut start = 0;
        while start < n {
            for i in 0..half {
                let u = a[start + i];
                let v = a[start + i + half] * twiddles[i * stride];
                a[start + i] = u + v;
                a[start + i + half] = u - v;
            }
            start += 2 * half;
        }
        half *= 2;
    }
    if inverse {
        let scale = Fr::from_u64(n as u64).inverse().ok_or("invalid size")?;
        for x in a {
            *x = *x * scale;
        }
    }
    Ok(())
}

/// Interpolate the even evaluations, then evaluate at the odd powers
/// of w[log+1]. At maximal two-adicity snarkjs uses Fr.shift instead.
pub fn odd_coset(a: &mut [Fr]) -> Result<(), &'static str> {
    let log = power(a.len())?;
    let inc = if log == 28 {
        Fr::from_u64(25)
    } else {
        root(log + 1)
    };
    fft(a, true)?;
    let mut factor = Fr::ONE;
    for x in &mut *a {
        *x = *x * factor;
        factor = factor * inc;
    }
    fft(a, false)
}

/// Inverse DIF emits bit-reversed coefficients, which forward DIT
/// consumes directly. Each inverse difference branch contributes one
/// coefficient-index bit, so fold its coset factor into that twiddle.
pub struct CosetPlan {
    inverse: Vec<Fr>,
    forward: Vec<Fr>,
    scale: Fr,
}

impl CosetPlan {
    pub fn new(n: usize) -> Result<Self, &'static str> {
        let log = power(n)?;
        let mut root = root(log);
        let mut inv = root.inverse().ok_or("invalid root")?;
        let mut shift = if log == 28 {
            Fr::from_u64(25)
        } else {
            self::root(log + 1)
        };
        let mut inverse = vec![Fr::ONE; n];
        let mut forward = vec![Fr::ONE; n];
        let mut half = n / 2;
        while half > 0 {
            inverse[half] = shift;
            for i in half + 1..2 * half {
                inverse[i] = inverse[i - 1] * inv;
                forward[i] = forward[i - 1] * root;
            }
            inv = inv.square();
            root = root.square();
            shift = shift.square();
            half /= 2;
        }
        Ok(Self {
            inverse,
            forward,
            scale: Fr::from_u64(n as u64).inverse().ok_or("size")?,
        })
    }
    pub fn bytes(&self) -> usize {
        self.inverse.len().saturating_mul(64)
    }
    pub fn transform(&self, v: &mut [Fr]) -> Result<(), &'static str> {
        if self.inverse.len() != v.len() {
            return Err("coset length");
        }
        let n = v.len();
        let mut h = n / 2;
        while h > 0 {
            let powers = &self.inverse[h..2 * h];
            for block in v.chunks_exact_mut(2 * h) {
                let (a, b) = block.split_at_mut(h);
                for j in 0..h {
                    let x = a[j];
                    let y = b[j];
                    if h >= n / 4 && y == Fr::ZERO {
                        if x != Fr::ZERO {
                            b[j] = x * powers[j]
                        }
                    } else {
                        a[j] = x + y;
                        b[j] = (x - y) * powers[j];
                    }
                }
            }
            h /= 2;
        }
        for x in &mut *v {
            *x = *x * self.scale
        }
        h = 1;
        while h < n {
            let powers = &self.forward[h..2 * h];
            for block in v.chunks_exact_mut(2 * h) {
                let (a, b) = block.split_at_mut(h);
                let x = a[0];
                let y = b[0];
                a[0] = x + y;
                b[0] = x - y;
                for j in 1..h {
                    let x = a[j];
                    let y = b[j] * powers[j];
                    a[j] = x + y;
                    b[j] = x - y;
                }
            }
            h *= 2;
        }
        Ok(())
    }
}

// Split at the most significant butterfly. At this boundary both
// half-length problems use the same shift squared and the same root
// squared. The n/2 plan scales by 2/n, hence the final factor of 1/2.
#[cfg(feature = "split")]
impl CosetPlan {
    pub fn open(&self, v: &mut [Fr]) -> Result<(), &'static str> {
        if v.len() != self.inverse.len() || v.len() < 2 {
            return Err("invalid split");
        }
        let h = v.len() / 2;
        let (a, b) = v.split_at_mut(h);
        for i in 0..h {
            let x = a[i];
            let y = b[i];
            a[i] = x + y;
            b[i] = (x - y) * self.inverse[h + i];
        }
        Ok(())
    }
    pub fn close(&self, v: &mut [Fr]) -> Result<(), &'static str> {
        if v.len() != self.forward.len() || v.len() < 2 {
            return Err("invalid split");
        }
        let h = v.len() / 2;
        let (a, b) = v.split_at_mut(h);
        let scale = Fr::from_u64(2).inverse().unwrap();
        for i in 0..h {
            let x = a[i];
            let y = b[i] * self.forward[h + i];
            a[i] = (x + y) * scale;
            b[i] = (x - y) * scale;
        }
        Ok(())
    }
}
