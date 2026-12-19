use crate::{
    fq::Fq,
    fr::Fr,
    g1::{G1, G1Affine},
    g2::{Fq2, G2, G2Affine},
    msm::Msm,
    ntt::CosetPlan,
    zkey::ZKey,
};

pub struct Proof {
    pub a: G1Affine,
    pub b: G2Affine,
    pub c: G1Affine,
    pub public_signals: Vec<Fr>,
}

fn check(key: &ZKey, witness: &[Fr]) -> Result<(), &'static str> {
    if witness.len() != key.variables() || witness[0] != Fr::ONE {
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

/// Independent jobs in H, B2, C, A, B1 order, largest windows first.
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
        let a = Msm::columns(&key.a, k, key.planes[3], 12).ok_or("A length")?;
        Ok(Self {
            h: Msm::columns(&key.h, h, key.planes[0], 13).ok_or("H length")?,
            b2: Msm::columns(&key.b2, k, key.planes[1], 12).ok_or("B2 length")?,
            c: Msm::columns(&key.c, &k[key.public + 1..], key.planes[2], 13).ok_or("C length")?,
            a,
            b1: Msm::columns(&key.b1, k, key.planes[4], 12).ok_or("B1 length")?,
        })
    }
    pub fn count(&self) -> usize {
        self.h.windows()
            + self.b2.windows()
            + self.c.windows()
            + self.a.windows()
            + self.b1.windows()
    }
    pub fn run(&self, mut i: usize) -> Window {
        if i < self.h.windows() {
            return Window::Base(self.h.window_sum(i));
        }
        i -= self.h.windows();
        if i < self.b2.windows() {
            return Window::Extension(self.b2.window_sum(i));
        }
        i -= self.b2.windows();
        for q in [&self.c, &self.a, &self.b1] {
            if i < q.windows() {
                return Window::Base(q.window_sum(i));
            }
            i -= q.windows();
        }
        panic!("invalid window")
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
        finish(
            key,
            witness,
            r,
            s,
            Sums {
                a: self.a.combine(a),
                b1: self.b1.combine(b1),
                b2: self.b2.combine(&ext),
                c: self.c.combine(c),
                h: self.h.combine(h),
            },
        )
    }
}

pub struct Sums {
    pub a: G1,
    pub b1: G1,
    pub b2: G2,
    pub c: G1,
    pub h: G1,
}
pub fn finish(key: &ZKey, witness: &[Fr], r: Fr, s: Fr, sums: Sums) -> Result<Proof, &'static str> {
    check(key, witness)?;
    let a = sums.a.add_mixed(key.alpha) + key.delta1.scale(r);
    let b1 = sums.b1.add_mixed(key.beta1) + key.delta1.scale(s);
    let b = sums.b2.add_mixed(key.beta2) + key.delta2.scale(s);
    let (a, b1) = a.affine_pair(b1);
    let c = sums.c + sums.h + a.scale(s) + b1.scale(r) + key.delta1.scale(-(r * s));
    Ok(Proof {
        a,
        b: b.to_affine(),
        c: c.to_affine(),
        public_signals: witness[1..=key.public].to_vec(),
    })
}

/// Supply fresh independent uniform field elements r and s for every proof.
/// Requires a trusted proving key and a satisfying witness.
pub fn prove(key: &ZKey, witness: &[Fr], r: Fr, s: Fr) -> Result<Proof, &'static str> {
    let plan = CosetPlan::new(key.domain_size())?;
    planned(key, witness, r, s, &plan)
}
pub fn planned(
    key: &ZKey,
    witness: &[Fr],
    r: Fr,
    s: Fr,
    plan: &CosetPlan,
) -> Result<Proof, &'static str> {
    let mut abc = evaluations(key, witness)?;
    for v in &mut abc {
        plan.transform(v)?
    }
    let h = h_scalars(&abc)?;
    drop(abc);
    let k = scalars(witness);
    #[cfg(feature = "glv")]
    if key.planes == [1; 5] {
        if key.query_counts()[4] != key.domain_size() || key.query_counts()[0] != key.variables() {
            return Err("expected full key");
        }
        let sums = chunk(key, &k, &h).ok_or("GLV")?;
        return finish(key, witness, r, s, sums);
    }
    let q = Queries::new(key, &k, &h)?;
    let mut results = Vec::with_capacity(q.count());
    for i in 0..q.count() {
        results.push(q.run(i))
    }
    q.finish(key, witness, r, s, &results)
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

/// Sum one worker's contiguous share. Blinding is applied just once
/// after the coordinator has collected every share.
pub fn chunk(key: &ZKey, k: &[Scalar], h: &[Scalar]) -> Option<Sums> {
    let [a, c, t] = key.offsets;
    let [na, _, _, nc, nh] = key.query_counts();
    let ka = k.get(a..a + na)?;
    let kc = k.get(key.public + 1..)?.get(c..c + nc)?;
    let kh = h.get(t..t + nh)?;
    #[cfg(feature = "glv")]
    if key.planes == [1; 5] {
        return Some(Sums {
            a: crate::glv::msm(&key.a, ka)?,
            b1: crate::glv::msm(&key.b1, ka)?,
            b2: Msm::new(&key.b2, ka)?.evaluate(),
            c: crate::glv::msm(&key.c, kc)?,
            h: crate::glv::msm(&key.h, kh)?,
        });
    }
    Some(Sums {
        a: Msm::columns(&key.a, ka, key.planes[3], 12)?.evaluate(),
        b1: Msm::columns(&key.b1, ka, key.planes[4], 12)?.evaluate(),
        b2: Msm::columns(&key.b2, ka, key.planes[1], 12)?.evaluate(),
        c: Msm::columns(&key.c, kc, key.planes[2], 13)?.evaluate(),
        h: Msm::columns(&key.h, kh, key.planes[0], 13)?.evaluate(),
    })
}

/// Strided windows of just one query. A worker can begin any of
/// queries 1..4 before the transforms supplying query 0 finish.
pub fn stripe(
    key: &ZKey,
    k: &[Scalar],
    h: &[Scalar],
    group: usize,
    id: usize,
    total: usize,
) -> Option<Vec<Window>> {
    if id >= total {
        return None;
    }
    let mut results = Vec::new();
    if group == 1 {
        let q = Msm::columns(&key.b2, k, key.planes[1], 12)?;
        for i in (id..q.windows()).step_by(total) {
            results.push(Window::Extension(q.window_sum(i)))
        }
    } else {
        let q = match group {
            0 => Msm::columns(&key.h, h, key.planes[0], 13)?,
            2 => Msm::columns(&key.c, k.get(key.public + 1..)?, key.planes[2], 13)?,
            3 => Msm::columns(&key.a, k, key.planes[3], 12)?,
            4 => Msm::columns(&key.b1, k, key.planes[4], 12)?,
            _ => return None,
        };
        for i in (id..q.windows()).step_by(total) {
            results.push(Window::Base(q.window_sum(i)))
        }
    }
    Some(results)
}
