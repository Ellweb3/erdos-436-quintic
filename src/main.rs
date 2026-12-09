// Erdős #436: Λ(k,m) via exhaustive search over completely multiplicative labelings
// f: N -> Z/k (label 0 = k-th power residue). A branch dies at the first run of m zeros
// r..r+m-1; Λ(k,m) (for the d=k part) = max over all branches of that r, if the tree is finite.
// Usage: erdos436 k=5 m=3 limit=1000000 [split=12] [threads=10]
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

fn arg(m: &HashMap<String, String>, k: &str, d: u64) -> u64 {
    m.get(k).map(|v| v.replace('_', "").parse::<f64>().unwrap() as u64).unwrap_or(d)
}

struct Res { max_r: u64, witness: Vec<(u32, u8)>, survivors: u64, nodes: u64, deepest_alive: u64 }

fn main() {
    let mut a = HashMap::new();
    for s in std::env::args().skip(1) { if let Some((k, v)) = s.split_once('=') { a.insert(k.to_string(), v.to_string()); } }
    let k = arg(&a, "k", 5) as u8;
    let m = arg(&a, "m", 3) as usize;
    let limit = arg(&a, "limit", 1_000_000) as usize;
    let split = arg(&a, "split", 10) as usize; // number of leading primes fixed per task
    let threads = arg(&a, "threads", thread::available_parallelism().map(|n| n.get() as u64).unwrap_or(1)) as usize;
    let node_cap = arg(&a, "nodecap", u64::MAX);

    // smallest prime factor sieve
    let mut spf = vec![0u32; limit + 1];
    for i in 2..=limit { if spf[i] == 0 { let mut j = i; while j <= limit { if spf[j] == 0 { spf[j] = i as u32; } j += i; } } }
    let primes: Vec<u32> = (2..=limit as u32).filter(|&i| spf[i as usize] == i).collect();
    // canonical representatives of nonzero labels under multiplication by units of Z/k
    let units: Vec<u8> = (1..k).filter(|&u| gcd(u as u64, k as u64) == 1).collect();
    let canon: Vec<u8> = (1..k).filter(|&v| units.iter().all(|&u| (u as u16 * v as u16 % k as u16) as u8 >= v)).collect();
    eprintln!("k={k} m={m} limit={limit} primes={} canon={:?} split={split} threads={threads}", primes.len(), canon);

    // enumerate prefixes: labels for the first `split` primes (with symmetry normalization)
    let split = split.min(primes.len());
    let mut prefixes: Vec<Vec<u8>> = vec![vec![]];
    for _ in 0..split {
        let mut nx = vec![];
        for p in &prefixes {
            let any_nz = p.iter().any(|&x| x != 0);
            if any_nz { for v in 0..k { let mut q = p.clone(); q.push(v); nx.push(q); } }
            else { let mut q = p.clone(); q.push(0); nx.push(q); for &v in &canon { let mut q = p.clone(); q.push(v); nx.push(q); } }
        }
        prefixes = nx;
    }
    eprintln!("tasks={}", prefixes.len());
    let ntasks = prefixes.len();
    let prefixes = Arc::new(prefixes);
    let spf = Arc::new(spf); let primes = Arc::new(primes); let canon = Arc::new(canon);
    let next = Arc::new(AtomicUsize::new(0));
    let done = Arc::new(AtomicU64::new(0));
    let best = Arc::new(Mutex::new(Res { max_r: 0, witness: vec![], survivors: 0, nodes: 0, deepest_alive: 0 }));
    let t0 = Instant::now();
    let mut hs = vec![];
    for _ in 0..threads {
        let (prefixes, spf, primes, canon, next, done, best) = (prefixes.clone(), spf.clone(), primes.clone(), canon.clone(), next.clone(), done.clone(), best.clone());
        hs.push(thread::spawn(move || {
            let mut val = vec![0u8; limit + 1];
            loop {
                let t = next.fetch_add(1, Ordering::Relaxed);
                if t >= prefixes.len() { break; }
                let r = dfs(k, m, limit, &spf, &primes, &canon, &prefixes[t], &mut val, node_cap);
                let mut b = best.lock().unwrap();
                b.nodes += r.nodes; b.survivors += r.survivors;
                if r.deepest_alive > b.deepest_alive { b.deepest_alive = r.deepest_alive; }
                if r.max_r > b.max_r { b.max_r = r.max_r; b.witness = r.witness;
                    eprintln!("  new max r={} (task {t}, {:.1}s)", b.max_r, t0.elapsed().as_secs_f64()); }
                let d = done.fetch_add(1, Ordering::Relaxed) + 1;
                if d % (ntasks as u64 / 20).max(1) == 0 { eprintln!("  {d}/{ntasks} tasks, nodes={}, max_r={}, survivors={}, {:.1}s", b.nodes, b.max_r, b.survivors, t0.elapsed().as_secs_f64()); }
            }
        }));
    }
    for h in hs { h.join().unwrap(); }
    let b = best.lock().unwrap();
    println!("k={k} m={m} limit={limit}: max_r={} survivors(reached limit)={} nodes={} time={:.1}s",
        b.max_r, b.survivors, b.nodes, t0.elapsed().as_secs_f64());
    if b.survivors == 0 { println!("TREE FINITE below limit => Lambda_k-part({k},{m}) = {}", b.max_r); }
    else { println!("tree NOT exhausted: some labeling avoids {m} zeros in a row up to {limit}"); }
    let w: Vec<String> = b.witness.iter().filter(|x| x.1 != 0).map(|(p, v)| format!("{p}:{v}")).collect();
    println!("witness nonzero prime labels (others 0): {}", w.join(" "));
}

fn gcd(a: u64, b: u64) -> u64 { if b == 0 { a } else { gcd(b, a % b) } }

fn dfs(k: u8, m: usize, limit: usize, spf: &[u32], primes: &[u32], canon: &[u8], prefix: &[u8], val: &mut [u8], node_cap: u64) -> Res {
    let mut res = Res { max_r: 0, witness: vec![], survivors: 0, nodes: 0, deepest_alive: 0 };
    // stack of indices into `primes` for branching primes beyond the prefix
    let mut stack: Vec<usize> = Vec::new();
    let mut any_nz_before: Vec<bool> = Vec::new(); // per stack entry: was any earlier prime nonzero
    let pre_nz = prefix.iter().any(|&x| x != 0);
    val[1] = 0;
    let mut pi = 0usize; // index of next prime to be assigned
    let mut n = 2usize;
    let dead = |val: &[u8], n: usize| -> bool { n >= m && (n + 1 - m..=n).all(|i| val[i] == 0) };
    let mut nz_count_stack = 0usize; // number of stack entries with nonzero label (to know any_nz)
    loop {
        // advance from n
        let mut died = false;
        while n <= limit {
            if spf[n] as usize == n {
                if pi < prefix.len() { val[n] = prefix[pi]; }
                else { stack.push(pi); any_nz_before.push(pre_nz || nz_count_stack > 0); val[n] = 0; }
                pi += 1;
            } else { let p = spf[n] as usize; val[n] = (val[p] + val[n / p]) % k; }
            res.nodes += 1;
            if dead(val, n) { died = true; break; }
            n += 1;
        }
        if died {
            let r = (n + 1 - m) as u64;
            if r > res.max_r { res.max_r = r; res.witness = primes[..pi].iter().map(|&p| (p, val[p as usize])).collect(); }
        } else { res.survivors += 1; res.deepest_alive = limit as u64; }
        if res.nodes > node_cap { res.survivors += 1; return res; }
        // backtrack: find deepest stack prime with a next value
        loop {
            let Some(&top) = stack.last() else { return res; };
            let p = primes[top] as usize;
            let cur = val[p];
            let anz = *any_nz_before.last().unwrap();
            let nextv = if anz { if cur + 1 < k { Some(cur + 1) } else { None } }
                        else { if cur == 0 { canon.first().copied() } else { canon.iter().copied().find(|&c| c > cur) } };
            if cur != 0 { nz_count_stack -= 1; }
            match nextv {
                Some(v) => { val[p] = v; nz_count_stack += 1; pi = top + 1; n = p;
                    // re-check at p and continue after it
                    res.nodes += 1;
                    if dead(val, n) { let r = (n + 1 - m) as u64; if r > res.max_r { res.max_r = r; res.witness = primes[..pi].iter().map(|&q| (q, val[q as usize])).collect(); } continue; }
                    n = p + 1; break; }
                None => { stack.pop(); any_nz_before.pop(); }
            }
        }
    }
}
