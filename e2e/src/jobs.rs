use crate::{
    fq::Fq,
    fr::Fr,
    g1::Coordinate,
    msm::Msm,
    prove::{self, Scalar, Window},
    zkey::ZKey,
};

// Split each independent table by window. The coordinator interleaves
// non-H work with the three transforms and returns records in table order.
pub fn part(
    key: &ZKey,
    w: &[Fr],
    h: &[Scalar],
    table: usize,
    id: usize,
    count: usize,
) -> Option<Vec<Window>> {
    if id >= count || count > 64 || w.len() != key.variables() || w[0] != Fr::ONE {
        return None;
    }
    if table == 0 {
        return stripe(Msm::new(&key.h, h)?, id, count, Window::Base);
    }
    let k = prove::scalars(w);
    match table {
        1 => stripe(Msm::new(&key.b2, &k)?, id, count, Window::Extension),
        2 => stripe(
            Msm::new(&key.c, &k[key.public + 1..])?,
            id,
            count,
            Window::Base,
        ),
        3 => stripe(Msm::new(&key.a, &k)?, id, count, Window::Base),
        4 => stripe(Msm::new(&key.b1, &k)?, id, count, Window::Base),
        _ => None,
    }
}

fn stripe<F: Coordinate>(
    q: Msm<'_, F>,
    id: usize,
    count: usize,
    wrap: fn(crate::g1::Jacobian<F>) -> Window,
) -> Option<Vec<Window>> {
    let mut results = Vec::new();
    let mut i = id;
    while i < q.windows() {
        results.push(wrap(q.window_sum(i)));
        i += count;
    }
    Some(results)
}

pub fn check_roots(key: &ZKey) -> usize {
    let mut n = 0;
    let three = Fq::from_u64(3);
    for table in [&key.a, &key.b1, &key.c, &key.h] {
        for p in table {
            if !p.is_identity() {
                let rhs = p.x.square() * p.x + three;
                let y = rhs.pow([
                    0x4f082305b61f3f52,
                    0x65e05aa45a1c72a3,
                    0x6e14116da0605617,
                    0xc19139cb84c680a,
                ]);
                if y != p.y && -y != p.y {
                    return 0;
                }
                n += 1;
            }
        }
    }
    n
}
