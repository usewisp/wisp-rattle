use wisp_groth16::{
    fr::Fr,
    g1::G1,
    ntt::CosetPlan,
    prove::{Proof, Queries, Window, evaluations, h_scalars, scalars},
    zkey::ZKey,
};
/// The caller participates in the thread budget. Use one on bare wasm32.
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
    let plan = CosetPlan::new(key.domain_size())?;
    if threads == 1 {
        for v in &mut abc {
            plan.transform(v)?;
        }
    } else {
        std::thread::scope(|scope| {
            let [a, b, c] = &mut abc;
            let first = scope.spawn(|| plan.transform(a));
            if threads >= 3 {
                let second = scope.spawn(|| plan.transform(b));
                plan.transform(c)?;
                second.join().unwrap()?;
            } else {
                plan.transform(b)?;
                plan.transform(c)?;
            }
            first.join().unwrap()
        })?;
    }
    let h = h_scalars(&abc)?;
    drop(abc);
    let k = scalars(witness);
    let queries = Queries::new(key, &k, &h)?;
    let mut results = Vec::with_capacity(queries.count());
    if threads == 1 {
        for i in 0..queries.count() {
            results.push(queries.run(i));
        }
    } else {
        parallel(&queries, threads, &mut results);
    }
    queries.finish(key, witness, r, s, &results)
}

fn parallel(queries: &Queries<'_>, threads: usize, results: &mut Vec<Window>) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    // Only ticket allocation is shared. Each thread owns its bucket storage,
    // and joins publish the window results to the caller.
    let next = AtomicUsize::new(0);
    let n = queries.count();
    let work = || {
        let mut local = Vec::new();
        loop {
            let id = next.fetch_add(1, Ordering::Relaxed);
            if id >= n {
                break;
            }
            local.push((id, queries.run(id)));
        }
        local
    };
    results.resize(n, Window::Base(G1::identity()));
    std::thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 1..threads.min(n) {
            handles.push(scope.spawn(work));
        }
        for (i, p) in work() {
            results[i] = p;
        }
        for handle in handles {
            for (i, p) in handle.join().unwrap() {
                results[i] = p;
            }
        }
    });
}
