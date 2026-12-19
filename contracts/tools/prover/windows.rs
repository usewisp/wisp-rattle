// Independently shift whole integers, keeping the carry between windows.
// Compare each signed window before the prover combines them.
use wisp_groth16::{
    fq::Fq,
    fr::Fr,
    g1::{G1, G1Affine},
    msm::Msm,
};

fn sample(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

fn shift(k: &mut [u64; 4], w: usize) -> usize {
    let mut r = 0;
    for limb in k.iter_mut().rev() {
        let v = (u128::from(r) << 64) | u128::from(*limb);
        *limb = (v >> w) as u64;
        r = v as u64 % (1 << w);
    }
    r as usize
}

fn test(ps: &[G1Affine], ns: &[[u64; 4]], w: usize) {
    let plan = Msm::new(ps, ns).unwrap();
    assert!(plan.windows() == 0 || plan.windows() == 256 / w + 1);
    let mut rest = ns.to_vec();
    let mut ones = G1::identity();
    for (p, k) in ps.iter().zip(&mut rest) {
        if *k == [1, 0, 0, 0] {
            ones = ones.add_mixed(*p);
            *k = [0; 4];
        }
    }
    let mut bits = vec![0; ns.len()];
    let mut sums = Vec::new();
    let half = 1 << (w - 1);
    for i in 0..256 / w + 1 {
        let mut bins = vec![G1::identity(); half + 1];
        for j in 0..ns.len() {
            let mut p = ps[j];
            let raw = shift(&mut rest[j], w);
            let d = if raw < half {
                raw + bits[j]
            } else {
                p.y = -p.y;
                2 * half - raw - bits[j]
            };
            bits[j] = usize::from(raw >= half);
            if d != 0 {
                bins[d] = bins[d].add_mixed(p);
            }
        }
        let mut row = G1::identity();
        let mut suffix = G1::identity();
        for j in (1..=half).rev() {
            suffix = suffix + bins[j];
            row = row + suffix;
        }
        let actual = if plan.windows() == 0 {
            G1::identity()
        } else {
            plan.window_sum(i)
        };
        assert_eq!(row.to_affine(), actual.to_affine());
        sums.push(row);
    }
    let mut result = G1::identity();
    for row in sums.iter().rev() {
        for _ in 0..w {
            result = result.double();
        }
        result = result + *row;
    }
    let expected = plan.evaluate().to_affine();
    assert_eq!((result + ones).to_affine(), expected);
    if w == 3 {
        let mut fold = G1::identity();
        for (a, k) in ps.iter().zip(ns) {
            let mut p = G1::identity();
            for limb in k.iter().rev() {
                for bit in (0..64).rev() {
                    p = p.double();
                    if (limb >> bit) & 1 != 0 {
                        p = p.add_mixed(*a);
                    }
                }
            }
            fold = fold + p;
        }
        assert_eq!(fold.to_affine(), expected);
    }
}

fn main() {
    let mut seed = 0x978a7e449467a253;
    let g = G1Affine {
        x: Fq::ONE,
        y: Fq::from_u64(2),
    };
    for i in 0..1024 {
        let a = g.scale(Fr::from_u64(sample(&mut seed))).to_affine();
        let b = g.scale(Fr::from_u64(sample(&mut seed))).to_affine();
        let mut ns: Vec<[u64; 4]> = (0..38)
            .map(|_| std::array::from_fn(|_| sample(&mut seed)))
            .collect();
        let ps: Vec<_> = (0..38)
            .map(|j| match j {
                2 => G1Affine::identity(),
                4 => G1Affine { x: a.x, y: -a.y },
                _ if j % 2 == 0 => a,
                _ => b,
            })
            .collect();
        ns[0] = [1, 0, 0, 0];
        ns[1] = [0; 4];
        if i % 8 == 0 {
            ns[3] = [u64::MAX; 4];
        }
        if i % 8 == 1 {
            ns[3] = [0; 4];
            ns[4] = [1, 0, 0, 0];
        }
        test(&ps[..5], &ns[..5], 3);
        test(&ps, &ns, 5);
    }
    println!(
        "1024 cases matched each at widths 3 and 5 for every signed window and combined MSM, including a 256-bit binary fold at width 3"
    );
}
