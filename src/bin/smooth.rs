// Lehmer–Lehmer–Mills–Selfridge (1962) method, generalised to any k, m.
// S = primes <= P (t of them). Windows W = (r..r+m-1), r <= N, all members S-smooth.
// An S-vector a in (Z/k)^t "is disposed" if some window has all member labels == 0,
// where label(n) = sum_i e_i(n) a_i mod k. If every S-vector is disposed by a window with r <= N,
// then every prime p ≡ 1 (mod k), p not in S, p > N+m, has a run of m k-th power residues starting at r <= N.
// DFS over a_1..a_t in prime order; at depth d check windows whose largest prime index is d.
// Usage: smooth k=5 m=3 P=1000 N=1e7 [split=8] [threads=10] [maxout=20]
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

fn arg(m: &HashMap<String, String>, k: &str, d: u64) -> u64 {
    m.get(k).map(|v| v.replace('_', "").parse::<f64>().unwrap() as u64).unwrap_or(d)
}
fn gcd(a: u64, b: u64) -> u64 { if b == 0 { a } else { gcd(b, a % b) } }

// window: m members, each a list of (dim index, exponent mod k)
struct Win { r: u64, start: u32, len: u32 } // into flat arrays: members separated by counts
struct Data { k: u8, m: usize, t: usize, by_dim: Vec<Vec<usize>>, wins: Vec<Win>, mem_len: Vec<u8>, terms: Vec<(u16, u8)> }

fn main() {
    let mut a = HashMap::new();
    for s in std::env::args().skip(1) { if let Some((k, v)) = s.split_once('=') { a.insert(k.to_string(), v.to_string()); } }
    let k = arg(&a, "k", 5) as u8; let m = arg(&a, "m", 3) as usize;
    let pmax = arg(&a, "P", 1000) as usize; let nmax = arg(&a, "N", 10_000_000) as usize;
    let split = arg(&a, "split", 8) as usize; let maxout = arg(&a, "maxout", 20);
    let threads = arg(&a, "threads", thread::available_parallelism().map(|n| n.get() as u64).unwrap_or(1)) as usize;
    let t0 = Instant::now();
    let lim = nmax + m;
    let mut spf = vec![0u32; lim + 1];
    for i in 2..=lim { if spf[i] == 0 { let mut j = i; while j <= lim { if spf[j] == 0 { spf[j] = i as u32; } j += i; } } }
    let sprimes: Vec<usize> = (2..=pmax.min(lim)).filter(|&i| spf[i] as usize == i).collect();
    let t = sprimes.len();
    let mut idx = vec![u16::MAX; pmax + 1]; for (i, &p) in sprimes.iter().enumerate() { idx[p] = i as u16; }
    // factor n into (dim, exp mod k), None if not S-smooth
    let fac = |mut n: usize| -> Option<Vec<(u16, u8)>> {
        let mut v: Vec<(u16, u8)> = vec![];
        while n > 1 { let p = spf[n] as usize; if p > pmax { return None; } let mut e = 0u32; while n % p == 0 { n /= p; e += 1; }
            let em = (e % k as u32) as u8; if em != 0 { v.push((idx[p], em)); } }
        Some(v)
    };
    let mut smooth: Vec<Option<Vec<(u16, u8)>>> = Vec::with_capacity(lim + 1);
    smooth.push(None);
    for n in 1..=lim { smooth.push(fac(n)); }
    let mut by_dim: Vec<Vec<usize>> = vec![vec![]; t + 1];
    let mut wins = vec![]; let mut mem_len = vec![]; let mut terms = vec![];
    let mut dim0 = None;
    for r in 1..=nmax {
        if (r..r + m).all(|n| smooth[n].is_some()) {
            let start = mem_len.len() as u32;
            let mut dim = 0usize;
            for n in r..r + m { let f = smooth[n].as_ref().unwrap(); mem_len.push(f.len() as u8);
                for &(d, e) in f { terms.push((d, e)); dim = dim.max(d as usize + 1); } }
            if dim == 0 && dim0.is_none() { dim0 = Some(r); }
            by_dim[dim].push(wins.len());
            wins.push(Win { r: r as u64, start, len: m as u32 });
        }
    }
    eprintln!("k={k} m={m} P={pmax} (t={t}) N={nmax}: windows={} (dim0={:?}) prep {:.1}s", wins.len(), dim0, t0.elapsed().as_secs_f64());
    if let Some(r) = dim0 { println!("trivial: window at r={r} is always residues"); return; }
    // term offsets per member
    let data = Arc::new(Data { k, m, t, by_dim, wins, mem_len, terms });
    // member term offsets: compute prefix over mem_len
    let mut off = vec![0u32; data.mem_len.len() + 1];
    for i in 0..data.mem_len.len() { off[i + 1] = off[i] + data.mem_len[i] as u32; }
    let off = Arc::new(off);
    let units: Vec<u8> = (1..k).filter(|&u| gcd(u as u64, k as u64) == 1).collect();
    let canon: Vec<u8> = (1..k).filter(|&v| units.iter().all(|&u| (u as u16 * v as u16 % k as u16) as u8 >= v)).collect();
    // prefixes over first `split` dims, pruned
    let split = split.min(t);
    let mut prefixes: Vec<Vec<u8>> = vec![vec![]];
    let mut a0 = vec![0u8; t];
    for d in 0..split {
        let mut nx = vec![];
        for p in &prefixes {
            let anz = p.iter().any(|&x| x != 0);
            let opts: Vec<u8> = if anz { (0..k).collect() } else { std::iter::once(0).chain(canon.iter().copied()).collect() };
            for v in opts { let mut q = p.clone(); q.push(v); a0[..=d].copy_from_slice(&q);
                if killed(&data, &off, &a0, d + 1, nmax as u64).is_none() { nx.push(q); } }
        }
        prefixes = nx;
    }
    eprintln!("live prefixes at depth {split}: {}", prefixes.len());
    let prefixes = Arc::new(prefixes);
    let next = Arc::new(AtomicUsize::new(0)); let nodes = Arc::new(AtomicU64::new(0));
    let out: Arc<Mutex<Vec<Vec<u8>>>> = Arc::new(Mutex::new(vec![]));
    let outcount = Arc::new(AtomicU64::new(0));
    let ntasks = prefixes.len();
    let mut hs = vec![];
    for _ in 0..threads {
        let (data, off, prefixes, next, nodes, out, outcount, canon) = (data.clone(), off.clone(), prefixes.clone(), next.clone(), nodes.clone(), out.clone(), outcount.clone(), canon.clone());
        hs.push(thread::spawn(move || {
            let t = data.t; let k = data.k;
            let mut a = vec![0u8; t];
            loop {
                let ti = next.fetch_add(1, Ordering::Relaxed);
                if ti >= prefixes.len() || outcount.load(Ordering::Relaxed) >= maxout { break; }
                let pre = &prefixes[ti]; a[..pre.len()].copy_from_slice(pre);
                let anz0 = pre.iter().any(|&x| x != 0);
                // iterative DFS over dims pre.len()..t
                let base = pre.len();
                let mut d = base; // next dim to assign
                let mut cnt: u64 = 0;
                if d == t { if killed(&data, &off, &a, t, nmax as u64).is_none() { outcount.fetch_add(1, Ordering::Relaxed); out.lock().unwrap().push(a.clone()); } continue; }
                let first = |anz: bool| -> u8 { let _ = anz; 0 };
                a[d] = first(anz0);
                loop {
                    cnt += 1;
                    let ok = killed_dim(&data, &off, &a, d + 1, nmax as u64).is_none();
                    if ok && d + 1 == t {
                        outcount.fetch_add(1, Ordering::Relaxed); out.lock().unwrap().push(a.clone());
                        if outcount.load(Ordering::Relaxed) >= maxout { break; }
                    }
                    if ok && d + 1 < t { d += 1; a[d] = 0; continue; }
                    // advance value at d, backtracking
                    loop {
                        let anz = anz0 || a[base..d].iter().any(|&x| x != 0);
                        let nv = if anz { if a[d] + 1 < k { Some(a[d] + 1) } else { None } }
                                 else if a[d] == 0 { canon.first().copied() } else { canon.iter().copied().find(|&c| c > a[d]) };
                        match nv { Some(v) => { a[d] = v; break; }
                                   None => { if d == base { d = usize::MAX; break; } d -= 1; } }
                    }
                    if d == usize::MAX { break; }
                }
                let tot = nodes.fetch_add(cnt, Ordering::Relaxed) + cnt;
                if ti % (ntasks / 20).max(1) == 0 { eprintln!("  task {ti}/{ntasks} nodes={tot} undisposed={} {:.1}s", outcount.load(Ordering::Relaxed), t0.elapsed().as_secs_f64()); }
            }
        }));
    }
    for h in hs { h.join().unwrap(); }
    let out = out.lock().unwrap();
    println!("k={k} m={m} P={pmax} t={t} N={nmax} windows={} nodes={} undisposed={}{} time={:.1}s",
        data.wins.len(), nodes.load(Ordering::Relaxed), out.len(), if out.len() as u64 >= maxout { "+ (stopped)" } else { "" }, t0.elapsed().as_secs_f64());
    if out.is_empty() { println!("ALL DISPOSED => every prime p≡1 mod {k}, p>{}, p∉S has a run of {m} residues starting at r ≤ {nmax}", nmax + m); }
    for v in out.iter().take(5) { let s: Vec<String> = v.iter().enumerate().filter(|x| *x.1 != 0).map(|(i, x)| format!("q{}:{}", i, x)).collect(); println!("undisposed: {}", s.join(" ")); }
}

#[inline]
fn win_zero(data: &Data, off: &[u32], a: &[u8], wi: usize) -> bool {
    let w = &data.wins[wi];
    for j in 0..w.len { let mi = (w.start + j) as usize; let mut s: u32 = 0;
        for &(d, e) in &data.terms[off[mi] as usize..off[mi + 1] as usize] { s += a[d as usize] as u32 * e as u32; }
        if s % data.k as u32 != 0 { return false; } }
    true
}
// windows with dimension exactly `dim` (1-based count of assigned dims)
fn killed_dim(data: &Data, off: &[u32], a: &[u8], dim: usize, nmax: u64) -> Option<u64> {
    for &wi in &data.by_dim[dim] { if data.wins[wi].r <= nmax && win_zero(data, off, a, wi) { return Some(data.wins[wi].r); } }
    None
}
fn killed(data: &Data, off: &[u32], a: &[u8], upto: usize, nmax: u64) -> Option<u64> {
    for d in 1..=upto { if let Some(r) = killed_dim(data, off, a, d, nmax) { return Some(r); } }
    None
}
