// Erdős #436 — Λ(k,m) via the Lehmer–Lehmer–Mills–Selfridge reduction, solved as a CSP with forward checking.
// Variables: labels a_q ∈ Z/k for primes q ≤ P. Window r: members r..r+m-1, all P-smooth, r ≤ N.
// The "adversary" wants every window to contain a member with nonzero label.
// UNSAT  => every prime p ≡ 1 (mod k), p > N+m, p > P, has a run of m k-th power residues starting at some r ≤ N.
// SAT with P ≥ N+m-1 (all primes) => infinitely many primes (Kummer/Chebotarev) have no such run starting at r ≤ N.
// Usage: csp k=5 m=3 P=1000 N=1e6 [split=10] [threads=10] [maxout=5] [extra=271,313]
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Instant;

fn arg(m: &HashMap<String, String>, k: &str, d: u64) -> u64 {
    m.get(k).map(|v| v.replace('_', "").parse::<f64>().unwrap() as u64).unwrap_or(d)
}
fn gcd(a: u64, b: u64) -> u64 { if b == 0 { a } else { gcd(b, a % b) } }

struct P {
    k: u8, t: usize,
    wr: Vec<u64>,                 // window start r
    wmem: Vec<u32>,               // per window: offset into members (m members each)
    moff: Vec<u32>,               // per member: offset into terms
    terms: Vec<(u32, u8)>,        // (var, exp mod k)
    wvars: Vec<Vec<u32>>,         // distinct vars per window
    adj: Vec<Vec<u32>>,           // windows per var
    free: Vec<bool>,              // var q: every window containing q has max var == q
    m: usize,
    primes: Vec<u64>,
}

struct St { val: Vec<u8>, dom: Vec<u8>, trail: Vec<(u32, u8)> }
const UN: u8 = 255;

impl P {
    // after assigning q: propagate to windows of q. returns false on conflict
    fn prop(&self, st: &mut St, q: usize) -> bool {
        let k = self.k as u32;
        for &w in &self.adj[q] {
            let w = w as usize;
            let mut un: i64 = -1; let mut nun = 0;
            for &v in &self.wvars[w] { if st.val[v as usize] == UN { nun += 1; un = v as i64; if nun > 1 { break; } } }
            if nun > 1 { continue; }
            // members: c + e*x_u
            let mut cs = [0u32; 8]; let mut es = [0u32; 8];
            let base = self.wmem[w] as usize;
            for j in 0..self.m {
                let mi = base + j; let (mut c, mut e) = (0u32, 0u32);
                for &(v, ex) in &self.terms[self.moff[mi] as usize..self.moff[mi + 1] as usize] {
                    if v as i64 == un && nun == 1 { e += ex as u32; } else { c += st.val[v as usize] as u32 * ex as u32; }
                }
                cs[j] = c % k; es[j] = e % k;
            }
            if nun == 0 {
                if (0..self.m).all(|j| cs[j] == 0) { return false; }
                continue;
            }
            let u = un as usize; let mut d = st.dom[u];
            for x in 0..k { if d >> x & 1 == 1 && (0..self.m).all(|j| (cs[j] + es[j] * x) % k == 0) { d &= !(1u8 << x); } }
            if d != st.dom[u] { st.trail.push((u as u32, st.dom[u])); st.dom[u] = d; if d == 0 { return false; } }
        }
        true
    }
    fn assign(&self, st: &mut St, q: usize, v: u8) -> bool { st.val[q] = v; self.prop(st, q) }
}

fn main() {
    let mut a = HashMap::new();
    for s in std::env::args().skip(1) { if let Some((k, v)) = s.split_once('=') { a.insert(k.to_string(), v.to_string()); } }
    let k = arg(&a, "k", 5) as u8; let m = arg(&a, "m", 3) as usize;
    let pmax = arg(&a, "P", 1000) as usize; let nmax = arg(&a, "N", 1_000_000) as usize;
    let split = arg(&a, "split", 10) as usize; let zlast = arg(&a, "zlast", 1) as u8; let maxout = arg(&a, "maxout", 5);
    let threads = arg(&a, "threads", thread::available_parallelism().map(|n| n.get() as u64).unwrap_or(1)) as usize;
    let extra: Vec<usize> = a.get("extra").map(|s| s.split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect()).unwrap_or_default();
    assert!(m <= 8 && k <= 8);
    let t0 = Instant::now();
    let lim = nmax + m;
    let mut spf = vec![0u32; lim + 1];
    for i in 2..=lim { if spf[i] == 0 { let mut j = i; while j <= lim { if spf[j] == 0 { spf[j] = i as u32; } j += i; } } }
    let mut sp: Vec<usize> = (2..=pmax.min(lim)).filter(|&i| spf[i] as usize == i).collect();
    for &e in &extra { if e <= lim && spf[e] as usize == e && !sp.contains(&e) { sp.push(e); } }
    sp.sort();
    let t = sp.len();
        let mut idxv = vec![u32::MAX; lim + 1]; for (i, &p) in sp.iter().enumerate() { idxv[p] = i as u32; }
    // smooth[n]: factorization or None
    let fac = |mut n: usize| -> Option<Vec<(u32, u8)>> {
        let mut v = vec![];
        while n > 1 { let p = spf[n] as usize; if idxv[p] == u32::MAX { return None; } let mut e = 0u32; while n % p == 0 { n /= p; e += 1; }
            let em = (e % k as u32) as u8; if em != 0 { v.push((idxv[p], em)); } }
        Some(v)
    };
    // ok[n]: n is S-smooth (computed incrementally: n/spf(n) < n)
    let mut ok = vec![false; lim + 1];
    ok[1] = true;
    for n in 2..=lim { let p = spf[n] as usize; ok[n] = idxv[p] != u32::MAX && ok[n / p]; }
    let mut wr = vec![]; let mut wmem = vec![]; let mut moff = vec![0u32]; let mut terms = vec![]; let mut wvars = vec![];
    let mut adj: Vec<Vec<u32>> = vec![vec![]; t];
    for r in 1..=nmax {
        if !(r..r + m).all(|n| ok[n]) { continue; }
        let w = wr.len() as u32; wr.push(r as u64); wmem.push((moff.len() - 1) as u32);
        let mut vs: Vec<u32> = vec![];
        for n in r..r + m { for (v, e) in fac(n).unwrap() { terms.push((v, e)); vs.push(v); } moff.push(terms.len() as u32); }
        vs.sort(); vs.dedup();
        if vs.is_empty() { println!("trivial window at r={r}: always all residues"); return; }
        for &v in &vs { adj[v as usize].push(w); }
        wvars.push(vs);
    }
    let free: Vec<bool> = (0..t).map(|q| adj[q].iter().all(|&w| *wvars[w as usize].last().unwrap() as usize == q)).collect();
    let nfree = free.iter().filter(|&&f| f).count();
    eprintln!("k={k} m={m} P={pmax} t={t} N={nmax}: windows={} free vars={nfree} prep {:.1}s", wr.len(), t0.elapsed().as_secs_f64());
    let pr = Arc::new(P { k, t, wr, wmem, moff, terms, wvars, adj, free, m, primes: sp.iter().map(|&x| x as u64).collect() });
    let units: Vec<u8> = (1..k).filter(|&u| gcd(u as u64, k as u64) == 1).collect();
    let canon: Vec<u8> = (1..k).filter(|&v| units.iter().all(|&u| (u as u16 * v as u16 % k as u16) as u8 >= v)).collect();
    let canon = Arc::new(canon);
    let full: u8 = ((1u16 << k) - 1) as u8;
    // build prefixes (values for first `split` vars) consistent under propagation
    let split = split.min(t);
    let mut prefixes: Vec<Vec<u8>> = vec![vec![]];
    for d in 0..split {
        let mut nx = vec![];
        for p in &prefixes {
            let anz = p.iter().any(|&x| x != 0);
            for v in 0..k {
                if !anz && v != 0 && !canon.contains(&v) { continue; }
                let mut q = p.clone(); q.push(v);
                let mut st = St { val: vec![UN; t], dom: vec![full; t], trail: vec![] };
                let mut good = true;
                for (i, &x) in q.iter().enumerate() { if st.dom[i] >> x & 1 == 0 || !pr.assign(&mut st, i, x) { good = false; break; } }
                if good { nx.push(q); }
                if pr.free[d] && good { break; } // free var: one value suffices
            }
        }
        prefixes = nx;
        if prefixes.is_empty() { break; }
    }
    eprintln!("live prefixes at depth {split}: {}", prefixes.len());
    let prefixes = Arc::new(prefixes);
    let next = Arc::new(AtomicUsize::new(0)); let nodes = Arc::new(AtomicU64::new(0));
    let sols: Arc<Mutex<Vec<Vec<u8>>>> = Arc::new(Mutex::new(vec![]));
    let nsol = Arc::new(AtomicU64::new(0));
    let ntasks = prefixes.len();
    let mut hs = vec![];
    for _ in 0..threads {
        let zlast = zlast; let (pr, prefixes, next, nodes, sols, nsol, canon) = (pr.clone(), prefixes.clone(), next.clone(), nodes.clone(), sols.clone(), nsol.clone(), canon.clone());
        hs.push(thread::spawn(move || {
            let t = pr.t; let k = pr.k;
            loop {
                let ti = next.fetch_add(1, Ordering::Relaxed);
                if ti >= prefixes.len() || nsol.load(Ordering::Relaxed) >= maxout { break; }
                let pre = &prefixes[ti];
                let mut st = St { val: vec![UN; t], dom: vec![full; t], trail: vec![] };
                let mut good = true;
                for (i, &x) in pre.iter().enumerate() { if !pr.assign(&mut st, i, x) { good = false; break; } }
                if !good { continue; }
                let anz0 = pre.iter().any(|&x| x != 0);
                // DFS: frames (var, trail_len, next value to try)
                let base = pre.len();
                let mut stack: Vec<(usize, usize, u8)> = vec![];
                let mut q = base; let mut cnt = 0u64;
                let mut start_v: u8 = 0; let mut first_nz: usize = usize::MAX; let mut hi: usize = base;
                'outer: loop {
                    if cnt & 4095 == 0 && nsol.load(Ordering::Relaxed) >= maxout { break 'outer; }
                    if q == t {
                        // solution
                        let c = nsol.fetch_add(1, Ordering::Relaxed);
                        if c < maxout { sols.lock().unwrap().push(st.val.clone()); }
                        if c + 1 >= maxout { break 'outer; }
                    } else {
                        // try values from start_v
                        let anz = anz0 || first_nz < q;
                        let mut placed = false;
                        let mut vi = start_v;
                        while vi < k {
                            let v = if zlast == 1 { (vi + 1) % k } else { vi };
                            if st.dom[q] >> v & 1 == 1 && (anz || v == 0 || canon.contains(&v)) {
                                let tl = st.trail.len();
                                cnt += 1;
                                if pr.assign(&mut st, q, v) {
                                    let nv = if pr.free[q] { k } else { vi + 1 };
                                    if v != 0 && first_nz == usize::MAX { first_nz = q; }
                                    stack.push((q, tl, nv)); q += 1; if q > hi { hi = q; } start_v = 0; placed = true; break;
                                }
                                // undo
                                while st.trail.len() > tl { let (u, d) = st.trail.pop().unwrap(); st.dom[u as usize] = d; }
                                st.val[q] = UN;
                            }
                            vi += 1;
                        }
                        if placed { continue; }
                    }
                    // backtrack
                    match stack.pop() {
                        None => break,
                        Some((pq, tl, nv)) => {
                            while st.trail.len() > tl { let (u, d) = st.trail.pop().unwrap(); st.dom[u as usize] = d; }
                            for i in pq..hi.min(t) { st.val[i] = UN; }
                            hi = pq; if first_nz >= pq { first_nz = usize::MAX; }
                            q = pq; start_v = nv;
                        }
                    }
                }
                let tot = nodes.fetch_add(cnt, Ordering::Relaxed) + cnt;
                if ntasks >= 20 && ti % (ntasks / 20) == 0 { eprintln!("  task {ti}/{ntasks} nodes={tot} sols={} {:.1}s", nsol.load(Ordering::Relaxed), t0.elapsed().as_secs_f64()); }
            }
        }));
    }
    for h in hs { h.join().unwrap(); }
    let sols = sols.lock().unwrap();
    let ns = nsol.load(Ordering::Relaxed);
    println!("k={k} m={m} P={pmax} t={t} N={nmax} windows={} nodes={} solutions={}{} time={:.1}s",
        pr.wr.len(), nodes.load(Ordering::Relaxed), ns, if ns >= maxout { "+" } else { "" }, t0.elapsed().as_secs_f64());
    if ns == 0 { println!("UNSAT: every prime p≡1 (mod {k}), p>{}, has a run of {m} {k}-th power residues starting at r ≤ {nmax}", (nmax + m).max(pmax)); }
    for s in sols.iter().take(3) {
        let nz: Vec<String> = s.iter().enumerate().filter(|x| *x.1 != 0 && *x.1 != UN).map(|(i, x)| format!("{}:{}", pr.primes[i], x)).collect();
        println!("SAT labels (nonzero; others 0): {}", nz.join(" "));
    }
}
