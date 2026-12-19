use std::thread;
use wisp_tree::{BLOCK, DEPTH, Fr, Mode, Tree, block, poseidon::hash2, zero_values};

// Disjoint parent slices share the preceding row. Leave the small top
// levels to the serial finisher to avoid creating tiny thread jobs.
pub fn full(leaves: Vec<Fr>, workers: usize) -> Tree {
    let zeros = zero_values();
    let mut rows = Vec::with_capacity(DEPTH);
    for h in 0..DEPTH {
        let input = if h == 0 { &leaves } else { &rows[h - 1] };
        let n = input.len().div_ceil(2);
        if n < 256 {
            break;
        }
        let mut row = vec![Fr::ZERO; n];
        let size = n.div_ceil(workers);
        let zero = zeros[h];
        thread::scope(|s| {
            for (j, part) in row.chunks_mut(size).enumerate() {
                s.spawn(move || {
                    for (k, v) in part.iter_mut().enumerate() {
                        let i = 2 * (j * size + k);
                        *v = hash2(input[i], input.get(i + 1).copied().unwrap_or(zero));
                    }
                });
            }
        });
        rows.push(row);
    }
    Tree::from_levels(leaves, rows).unwrap()
}

pub fn compact(leaves: Vec<Fr>, watch: &[usize], workers: usize) -> Tree {
    let data = thread::scope(|s| {
        let mut jobs = Vec::new();
        let blocks = leaves.len().div_ceil(BLOCK);
        let input = &leaves;
        for j in 0..workers {
            jobs.push(s.spawn(move || {
                let mut out = Vec::new();
                for i in j * blocks / workers..(j + 1) * blocks / workers {
                    let local: Vec<_> = watch
                        .iter()
                        .filter(|&&x| x / BLOCK == i)
                        .map(|x| x % BLOCK)
                        .collect();
                    let chunk = &input[i * BLOCK..input.len().min((i + 1) * BLOCK)];
                    out.extend(block(Mode::Compact, chunk, &local).unwrap());
                }
                out
            }));
        }
        let mut data = vec![];
        for job in jobs {
            data.extend(job.join().unwrap());
        }
        data
    });
    Tree::assemble(Mode::Compact, leaves, watch, &data).unwrap()
}
