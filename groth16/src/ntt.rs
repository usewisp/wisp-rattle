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
