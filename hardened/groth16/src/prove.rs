use crate::{
    fq::Fq,
    fr::Fr,
    g1::{G1, G1Affine},
    g2::{Fq2, G2, G2Affine},
    msm::Msm,
    ntt::odd_coset,
    zkey::ZKey,
};

pub struct Proof {
    pub a: G1Affine,
    pub b: G2Affine,
    pub c: G1Affine,
    pub public_signals: Vec<Fr>,
}

fn check(key: &ZKey, witness: &[Fr]) -> Result<(), &'static str> {
    if witness.len() != key.variables() || witness.first() != Some(&Fr::ONE) {
        return Err("wrong witness");
    }
    Ok(())
}

/// The three vectors can be transformed independently.
pub fn evaluations(key: &ZKey, witness: &[Fr]) -> Result<[Vec<Fr>; 3], &'static str> {
    check(key, witness)?;
    let n = key.domain_size();
    let mut a = vec![Fr::ZERO; n];
    let mut b = vec![Fr::ZERO; n];
    for term in &key.coeffs {
        let v = term.value * witness[term.signal];
        if term.matrix == 0 {
            a[term.row] = a[term.row] + v;
        } else {
            b[term.row] = b[term.row] + v;
        }
    }
    let mut c = Vec::with_capacity(n);
    for i in 0..n {
        c.push(a[i] * b[i]);
    }
    Ok([a, b, c])
}

pub type Scalar = [u64; 4];

pub fn h_scalars([a, b, c]: &[Vec<Fr>; 3]) -> Result<Vec<Scalar>, &'static str> {
    let n = a.len();
    if b.len() != n || c.len() != n {
        return Err("coset lengths");
    }
    let mut h = Vec::with_capacity(n);
    for i in 0..n {
        h.push((a[i] * b[i] - c[i]).limbs())
    }
    Ok(h)
}

pub fn scalars(witness: &[Fr]) -> Vec<Scalar> {
    let mut k = Vec::with_capacity(witness.len());
    for x in witness {
        k.push(x.limbs());
    }
    k
}

/// Independent jobs in H, B2, C, A, B1 order, 64 windows per query.
/// Worker results are trusted in the same way as the input tables.
pub struct Queries<'a> {
    h: Msm<'a, Fq>,
    b2: Msm<'a, Fq2>,
    c: Msm<'a, Fq>,
    a: Msm<'a, Fq>,
    b1: Msm<'a, Fq>,
}
#[derive(Clone, Copy)]
pub enum Window {
    Base(G1),
    Extension(G2),
}

impl<'a> Queries<'a> {
    pub fn new(key: &'a ZKey, k: &'a [Scalar], h: &'a [Scalar]) -> Result<Self, &'static str> {
        let a = Msm::new(&key.a, k).ok_or("A length")?;
        Ok(Self {
            h: Msm::new(&key.h, h).ok_or("H length")?,
            b2: Msm::new(&key.b2, k).ok_or("B2 length")?,
            c: Msm::new(&key.c, &k[key.public + 1..]).ok_or("C length")?,
            a,
            b1: Msm::new(&key.b1, k).ok_or("B1 length")?,
        })
    }
    pub fn count(&self) -> usize {
        self.h.windows()
            + self.b2.windows()
            + self.c.windows()
            + self.a.windows()
            + self.b1.windows()
    }
    pub fn run(&self, mut i: usize) -> Option<Window> {
        if i < self.h.windows() {
            return Some(Window::Base(self.h.window_sum(i)?));
        }
        i -= self.h.windows();
        if i < self.b2.windows() {
            return Some(Window::Extension(self.b2.window_sum(i)?));
        }
        i -= self.b2.windows();
        for q in [&self.c, &self.a, &self.b1] {
            if i < q.windows() {
                return Some(Window::Base(q.window_sum(i)?));
            }
            i -= q.windows();
        }
        None
    }
    pub fn finish(
        &self,
        key: &ZKey,
        witness: &[Fr],
        r: Fr,
        s: Fr,
        results: &[Window],
    ) -> Result<Proof, &'static str> {
        check(key, witness)?;
        if results.len() != self.count() {
            return Err("window count");
        }
        let mut base = Vec::new();
        let mut ext = Vec::new();
        for (i, &point) in results.iter().enumerate() {
            let is_ext = i >= self.h.windows() && i < self.h.windows() + self.b2.windows();
            match point {
                Window::Base(p) if !is_ext => base.push(p),
                Window::Extension(p) if is_ext => ext.push(p),
                _ => return Err("window group"),
            }
        }
        let (h, rest) = base.split_at(self.h.windows());
        let (c, rest) = rest.split_at(self.c.windows());
        let (a, b1) = rest.split_at(self.a.windows());
        let p = Self::assemble(
            key,
            witness,
            r,
            s,
            [
                self.a.combine(a)?,
                self.b1.combine(b1)?,
                self.c.combine(c)?,
                self.h.combine(h)?,
            ],
            self.b2.combine(&ext)?,
        );
        base.fill(G1::identity());
        ext.fill(G2::identity());
        std::hint::black_box((&base, &ext));
        p
    }
    fn assemble(
        key: &ZKey,
        witness: &[Fr],
        r: Fr,
        s: Fr,
        [a, b1, c, h]: [G1; 4],
        b: G2,
    ) -> Result<Proof, &'static str> {
        let a = a.add_mixed(key.alpha) + key.delta1.scale(r);
        let b1 = b1.add_mixed(key.beta1) + key.delta1.scale(s);
        let b = b.add_mixed(key.beta2) + key.delta2.scale(s);
        let (a, b1) = a.affine_pair(b1);
        let c = c + h + a.scale(s) + b1.scale(r) + key.delta1.scale(-(r * s));
        Ok(Proof {
            a,
            b: b.to_affine(),
            c: c.to_affine(),
            public_signals: witness[1..=key.public].to_vec(),
        })
    }
}

/// Supply fresh independent uniform field elements r and s for every proof.
/// Requires a trusted proving key and a satisfying witness.
pub fn prove(key: &ZKey, witness: &[Fr], r: Fr, s: Fr) -> Result<Proof, &'static str> {
    prove_with_threads(key, witness, r, s, 1)
}

/// Positive thread budgets are accepted for compatibility. Execution is serial.
pub fn prove_with_threads(
    key: &ZKey,
    witness: &[Fr],
    r: Fr,
    s: Fr,
    threads: usize,
) -> Result<Proof, &'static str> {
    if threads == 0 {
        return Err("zero threads");
    }
    let mut abc = evaluations(key, witness)?;
    let h = make_h(&mut abc);
    for v in &mut abc {
        v.fill(Fr::ZERO);
    }
    std::hint::black_box(&abc);
    let mut h = h?;
    let mut k = scalars(witness);
    let proof = match Queries::new(key, &k, &h) {
        Ok(q) => Queries::assemble(
            key,
            witness,
            r,
            s,
            [
                q.a.evaluate(),
                q.b1.evaluate(),
                q.c.evaluate(),
                q.h.evaluate(),
            ],
            q.b2.evaluate(),
        ),
        Err(e) => Err(e),
    };
    h.fill([0; 4]);
    k.fill([0; 4]);
    std::hint::black_box((&k, &h));
    proof
}

fn make_h(abc: &mut [Vec<Fr>; 3]) -> Result<Vec<Scalar>, &'static str> {
    for v in &mut *abc {
        odd_coset(v)?;
    }
    h_scalars(abc)
}

// Repeated long division by ten. The high word of t is at most nine.
fn decimal(mut words: [u64; 4]) -> String {
    let mut digits = [0u8; 78];
    let mut n = 0;
    loop {
        let mut rem = 0u128;
        for i in (0..4).rev() {
            let t = (rem << 64) + words[i] as u128;
            words[i] = (t / 10) as u64;
            rem = t % 10;
        }
        digits[n] = b'0' + rem as u8;
        n += 1;
        if words == [0; 4] {
            break;
        }
    }
    let mut out = String::new();
    for i in (0..n).rev() {
        out.push(digits[i] as char);
    }
    out
}
fn pair(a: &str, b: &str) -> String {
    format!("[\n   \"{}\",\n   \"{}\"\n  ]", a, b)
}
fn triple(a: &str, b: &str, c: &str) -> String {
    format!("[\n  {},\n  {},\n  {}\n ]", a, b, c)
}
fn g1(p: G1Affine) -> String {
    if p.is_identity() {
        return triple("\"0\"", "\"1\"", "\"0\"");
    }
    let x = format!("\"{}\"", decimal(p.x.limbs()));
    let y = format!("\"{}\"", decimal(p.y.limbs()));
    triple(&x, &y, "\"1\"")
}
fn g2(p: G2Affine) -> String {
    let one = pair("1", "0");
    if p.is_identity() {
        let zero = pair("0", "0");
        return triple(&zero, &one, &zero);
    }
    let x = pair(&decimal(p.x.0.limbs()), &decimal(p.x.1.limbs()));
    let y = pair(&decimal(p.y.0.limbs()), &decimal(p.y.1.limbs()));
    triple(&x, &y, &one)
}
impl Proof {
    pub fn proof_json(&self) -> String {
        format!(
            "{{\n \"pi_a\": {},\n \"pi_b\": {},\n \"pi_c\": {},\n \"protocol\": \"groth16\",\n \"curve\": \"bn128\"\n}}",
            g1(self.a),
            g2(self.b),
            g1(self.c)
        )
    }
    pub fn public_json(&self) -> String {
        let mut out = String::from("[");
        for i in 0..self.public_signals.len() {
            if i > 0 {
                out.push(',');
            }
            out.push_str("\n \"");
            out.push_str(&decimal(self.public_signals[i].limbs()));
            out.push('"');
        }
        if !self.public_signals.is_empty() {
            out.push('\n');
        }
        out.push(']');
        out
    }
}
