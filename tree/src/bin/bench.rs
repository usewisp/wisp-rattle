#[path = "../../tools/meter.rs"]
mod meter;
#[path = "../../tools/parallel.rs"]
mod parallel;
use std::{hint::black_box, time::Instant};
use wisp_tree::{Fr, Mode, Tree};

fn leaves(n: usize) -> Vec<Fr> {
    (1..=n as u32)
        .map(|i| {
            let mut buf = [0; 32];
            buf[..4].copy_from_slice(&i.to_le_bytes());
            buf[28..].copy_from_slice(&i.to_le_bytes());
            Fr::from_le_bytes(buf).unwrap()
        })
        .collect()
}

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let n = args.get(1).map_or(100000, |v| v.parse().unwrap());
    let count = args.get(2).map_or(1, |v| v.parse().unwrap());
    assert!((16..=1_020_000).contains(&n) && (1..=32).contains(&count));
    let layout = args.get(3).map_or("full", String::as_str);
    let reserved = args.get(4).is_some_and(|v| v == "reserve");
    let mode = match layout {
        "compact" => Mode::Compact,
        "full" => Mode::Full,
        _ => panic!("layout"),
    };
    let watch: Vec<_> = (0..16).map(|i| (n - 1) * i / 15).collect();
    let input = leaves(n + 20000);
    let prefix = input[..n].to_vec();
    let start = Instant::now();
    let t = match (count, mode) {
        (1, _) => Tree::build(mode, prefix, &watch).unwrap(),
        (_, Mode::Full) => parallel::full(prefix, count),
        (_, Mode::Compact) => parallel::compact(prefix, &watch, count),
    };
    let build = ms(start);
    let root = t.root().to_decimal();
    let start = Instant::now();
    for i in 0..10000 {
        black_box(t.cached_path(black_box(watch[i % 16])).unwrap());
    }
    let path_us = ms(start) / 10.;
    let start = Instant::now();
    for _ in 0..10000 {
        assert_eq!(t.index_of(black_box(input[n - 1])), Some(n - 1));
    }
    let lookup = ms(start) / 10.;
    for &i in &watch {
        assert!(t.cached_path(i).unwrap().verify(input[i], t.root()));
    }
    let mut extra = String::new();
    if args.get(4).is_some_and(|v| v == "late") {
        assert_eq!(mode, Mode::Compact);
        let mut tree = t;
        let i = n / 2;
        assert!(tree.cached_path(i).is_none());
        let before = tree.bytes();
        let start = Instant::now();
        tree.watch(i).unwrap();
        let watch_ms = ms(start);
        let growth = tree.bytes() - before;
        assert!(tree.cached_path(i).unwrap().verify(input[i], tree.root()));
        tree.append(&input[n..n + 1000], &[]).unwrap();
        assert!(tree.cached_path(i).unwrap().verify(input[i], tree.root()));
        println!(
            r#"{{"n":{n},"root":"{root}","root1000":"{}","build":{build},"watch":{watch_ms},"growth":{growth}}}"#,
            tree.root().to_decimal()
        );
        return;
    }
    if count == 1 || reserved {
        let start = Instant::now();
        let data = t.save().unwrap();
        let save = ms(start);
        let start = Instant::now();
        let mut loaded = Tree::load(&data).unwrap();
        let load = ms(start);
        assert_eq!(loaded.root(), t.root());
        extra.push_str(&format!(
            r#","save":{save},"load":{load},"snapshot":{}"#,
            data.len()
        ));
        for k in [1000, 20000] {
            if k == 20000 {
                loaded = Tree::load(&data).unwrap();
            }
            let old = loaded.bytes();
            if reserved {
                let start = Instant::now();
                loaded.reserve_append(20000, 1).unwrap();
                extra.push_str(&format!(r#","reserve{k}":{}"#, ms(start)));
            }
            let before = meter::read();
            let start = Instant::now();
            loaded.append(&input[n..n + k], &[n + k - 1]).unwrap();
            let elapsed = ms(start);
            let after = meter::read();
            if reserved {
                assert_eq!(before, after);
            }
            let growth = loaded.bytes() - old;
            for i in watch.iter().copied().chain([n + k - 1]) {
                assert!(
                    loaded
                        .cached_path(i)
                        .unwrap()
                        .verify(input[i], loaded.root())
                );
            }
            assert_eq!(loaded.index_of(input[n + k - 1]), Some(n + k - 1));
            extra.push_str(&format!(r#","append{k}":{elapsed},"root{k}":"{}","growth{k}":{growth},"alloc{k}":{},"realloc{k}":{},"requested{k}":{}"#,loaded.root().to_decimal(),after[0]-before[0],after[1]-before[1],after[2]-before[2]));
        }
    }
    println!(
        r#"{{"mode":"native","layout":"{layout}","n":{n},"count":{count},"build":{build},"bytes":{},"pathUs":{path_us},"lookupUs":{lookup},"root":"{root}"{extra}}}"#,
        t.bytes()
    );
}
