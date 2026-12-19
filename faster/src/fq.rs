prime_field!(
    Fq,
    [
        0x3c208c16d87cfd47,
        0x97816a916871ca8d,
        0xb85045b68181585d,
        0x30644e72e131a029
    ],
    0x87d20782e4866389,
    [
        0xd35d438dc58f0d9d,
        0x0a78eb28f5c70b3d,
        0x666ea36f7879462c,
        0x0e0a77c19a07df2f
    ],
    [
        0xf32cfc5b538afa89,
        0xb5e71911d44501fb,
        0x47ab1eff0a417ff6,
        0x06d89f71cab8351f
    ]
);

impl Fq {
    #[inline]
    pub(crate) fn mul_sums(self, b: Self, c: Self, d: Self) -> Self {
        // Both sums are below 2p. 4p < R, so their product is below
        // pR and one final subtraction suffices. During scanning,
        // t < 3p since the multiplicand is below 2p.
        Self(field::mont(
            field::sum(self.0, b.0),
            field::sum(c.0, d.0),
            Self::MODULUS,
            Self::INV,
        ))
    }
}

#[cfg(feature = "lazy")]
impl Fq {
    // x + p - y is in (0,2p). Skip the intermediate reduction.
    pub(crate) fn mul_diff(self, x: Self, y: Self) -> Self {
        let diff = field::diff(field::sum(x.0, Self::MODULUS), y.0).0;
        Self(field::mont(self.0, diff, Self::MODULUS, Self::INV))
    }
}
impl Fq {
    pub(crate) const BETA: Self = Self([
        0x71930c11d782e155,
        0xa6bb947cffbe3323,
        0xaa303344d4741444,
        0x2c3b3f0d26594943,
    ]);
}
