use crate::constants::{ATE, FROB2, FROB3, TWIST_B};
use crate::{
    fq::Fq,
    fr::Fr,
    g1::{Coordinate, G1Affine},
    g2::{Fq2, G2, G2Affine},
    tower::Fq12,
};

pub(crate) fn valid_g1(p: G1Affine) -> bool {
    // The base curve has cofactor one.
    p.y.square() == p.x.square() * p.x + Fq::from_u64(3)
}
pub(crate) fn valid_g2(q: G2Affine) -> bool {
    q.y.square() == q.x.square() * q.x + TWIST_B && q.scale_words(Fr::MODULUS).z == Fq2::ZERO
}
fn psi(q: G2Affine) -> G2Affine {
    G2Affine {
        x: q.x.conj() * FROB2,
        y: q.y.conj() * FROB3,
    }
}

// Twist map (x,y) -> (x w²,y w³). Lines evaluated at P have
// coefficients on y_P, x_P w and w³. Vertical denominators and
// projective scale factors lie in Fq6 and die in the easy exponent.
#[derive(Clone, Copy)]
struct Line(Fq2, Fq2, Fq2);

fn tangent(t: &mut G2) -> Line {
    let G2 { x, y, z } = *t;
    let zz = z.square();
    let xx = x.square();
    let yy = y.square();
    let m = xx + xx + xx;
    let yz = y * z;
    let nz = yz + yz;
    let v = x * yy;
    let s = v + v;
    let d = s + s;
    let nx = m.square() - d - d;
    let two = (yy + yy).square();
    *t = G2 {
        x: nx,
        y: m * (d - nx) - two - two,
        z: nz,
    };
    Line(nz * zz, -(m * zz), m * x - yy - yy)
}
fn chord(t: &mut G2, q: G2Affine) -> Line {
    let G2 { x, y, z } = *t;
    let zz = z.square();
    let h = q.x * zz - x;
    let r = q.y * zz * z - y;
    let nz = h * z;
    let hh = h.square();
    let hhh = h * hh;
    let v = x * hh;
    let nx = r.square() - hhh - v - v;
    *t = G2 {
        x: nx,
        y: r * (v - nx) - y * hhh,
        z: nz,
    };
    Line(nz, -r, r * q.x - nz * q.y)
}

pub(crate) struct Lines(Vec<Line>);
impl Lines {
    // Only called on checked nonzero r-torsion points. Every iteration
    // uses the same scalar prefix, independent of Q.
    pub(crate) fn new(q: G2Affine) -> Self {
        let mut lines = Vec::with_capacity(102);
        let mut t = q.jacobian();
        for i in (0..64).rev() {
            lines.push(tangent(&mut t));
            if (ATE >> i) & 1 != 0 {
                lines.push(chord(&mut t, q));
            }
        }
        let q1 = psi(q);
        let mut q2 = psi(q1);
        q2.y = -q2.y;
        lines.push(chord(&mut t, q1));
        lines.push(chord(&mut t, q2));
        Self(lines)
    }
}

fn step(mut f: Fq12, terms: &[(G1Affine, &Lines)], i: usize) -> Fq12 {
    for &(p, lines) in terms {
        if !p.is_identity() {
            let Line(a, b, c) = lines.0[i];
            f = f.line(a.scale(p.y), b.scale(p.x), c);
        }
    }
    f
}
pub(crate) fn miller(terms: &[(G1Affine, &Lines)]) -> Fq12 {
    let mut f = Fq12::ONE;
    let mut j = 0;
    for i in (0..64).rev() {
        f = step(f.square(), terms, j);
        j += 1;
        if (ATE >> i) & 1 != 0 {
            f = step(f, terms, j);
            j += 1;
        }
    }
    step(step(f, terms, j), terms, j + 1)
}

/// Optimal ate pairing on finite, checked affine points.
pub fn pairing(p: G1Affine, q: G2Affine) -> Option<Fq12> {
    if !valid_g1(p) || !valid_g2(q) {
        return None;
    }
    miller(&[(p, &Lines::new(q))]).final_exponentiation()
}
