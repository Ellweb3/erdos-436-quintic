// For an explicit labeling f(q) = 0 for q in Z (zero set), else 1 (mod k), find the first r with
// f(r)=f(r+1)=...=f(r+m-1)=0, where f(n) = (number of prime factors of n outside Z, with multiplicity) mod k.
// Segmented sieve; parallel over segments. Usage: firsttrip k=5 m=3 zero=2,5,7 max=1e11 seg=1e7
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;
fn main() {
    let mut a = HashMap::new();
    for s in std::env::args().skip(1) { if let Some((k, v)) = s.split_once('=') { a.insert(k.to_string(), v.to_string()); } }
    let g = |k: &str, d: f64| a.get(k).map(|v| v.parse::<f64>().unwrap()).unwrap_or(d) as u64;
    let k = g("k", 5.0) as u32; let count = g("count", 0.0) == 1; let m = g("m", 3.0) as usize; let max = g("max", 1e10); let seg = g("seg", 1e7);
    let zero: Vec<u64> = a.get("zero").map(|s| s.split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect()).unwrap_or_default();
    let threads = g("threads", 10.0) as usize;
    let defl = g("def", 1.0) as u32;
    let mut labs: HashMap<u64, u32> = HashMap::new();
    for &z in &zero { labs.insert(z, 0); }
    if let Some(sx) = a.get("lab") { for x in sx.split(',').filter(|x| !x.is_empty()) { let (p, v) = x.split_once(':').unwrap(); labs.insert(p.parse().unwrap(), v.parse().unwrap()); } }
    // modlab=M:l_0,l_1,...,l_{M-1}: label of prime p (not in lab/zero) = l[p % M]
    let (mmod, mtab): (u64, Vec<u32>) = if let Some(sx) = a.get("modlab") { let (mm, t) = sx.split_once(':').unwrap();
        (mm.parse().unwrap(), t.split(',').map(|x| x.parse().unwrap()).collect()) } else { (0, vec![]) };
    let mtab = Arc::new(mtab);
    let labs = Arc::new(labs);
    let sq = (max as f64).sqrt() as usize + 2;
    let mut comp = vec![false; sq + 1]; let mut primes = vec![];
    for i in 2..=sq { if !comp[i] { primes.push(i as u64); let mut j = i * i; while j <= sq { comp[j] = true; j += i; } } }
    let lab_of = |p: u64| -> u32 { if let Some(v) = labs.get(&p) { *v } else if mmod > 0 { mtab[(p % mmod) as usize] } else { defl } };
    let plab: Vec<u32> = primes.iter().map(|&p| lab_of(p)).collect();
    let primes = Arc::new(primes); let zero = Arc::new(zero); let plab = Arc::new(plab);
    let nseg = (max + seg - 1) / seg;
    let next = Arc::new(AtomicU64::new(0)); let best = Arc::new(AtomicU64::new(u64::MAX));
    let t0 = Instant::now();
    let stats: Arc<std::sync::Mutex<Vec<(u64, u64, u64, f64, f64)>>> = Arc::new(std::sync::Mutex::new(vec![]));
    let mut hs = vec![];
    for _ in 0..threads {
        let (primes, zero, next, best, plab, labs, stats, mtab) = (primes.clone(), zero.clone(), next.clone(), best.clone(), plab.clone(), labs.clone(), stats.clone(), mtab.clone());
        let lab_of = move |p: u64| -> u32 { if let Some(v) = labs.get(&p) { *v } else if mmod > 0 { mtab[(p % mmod) as usize] } else { defl } };
        let _ = &zero;
        hs.push(thread::spawn(move || {
            let mut rem = vec![0u64; seg as usize + m]; let mut cnt = vec![0u8; seg as usize + m];
            loop {
                let s = next.fetch_add(1, Ordering::Relaxed);
                if s >= nseg { break; }
                let lo = s * seg + 1; // segment [lo, lo+seg+m-1)
                if !count && lo > best.load(Ordering::Relaxed) { break; }
                let len = seg as usize + m - 1;
                for i in 0..len { rem[i] = lo + i as u64; cnt[i] = 0; }
                for (pi, &p) in primes.iter().enumerate() {
                    if p * p > lo + len as u64 { break; }
                    let lp = plab[pi];
                    let st = ((lo + p - 1) / p) * p;
                    let mut x = st;
                    while x < lo + len as u64 {
                        let i = (x - lo) as usize;
                        let mut e = 0u32; while rem[i] % p == 0 { rem[i] /= p; e += 1; }
                        cnt[i] = ((cnt[i] as u32 + e * lp) % k) as u8;
                        x += p;
                    }
                }
                if count {
                    let mut z = vec![false; len];
                    for i in 0..len { let mut c = cnt[i] as u32; if rem[i] > 1 { c += lab_of(rem[i]); } z[i] = c % k == 0; }
                    let (mut nz, mut nr, mut lz, mut lr) = (0u64, 0u64, 0f64, 0f64);
                    for i in 0..seg as usize { let n = lo + i as u64; if n > max { break; } if z[i] { nz += 1; lz += 1.0 / n as f64; }
                        if i + m <= len && (0..m).all(|j| z[i + j]) { nr += 1; lr += 1.0 / n as f64; } }
                    stats.lock().unwrap().push((s, nz, nr, lz, lr));
                    continue;
                }
                let mut run = 0usize;
                for i in 0..len {
                    let mut c = cnt[i] as u32;
                    if rem[i] > 1 { c += lab_of(rem[i]); }
                    if c % k == 0 { run += 1; if run >= m { let r = lo + (i + 1 - m) as u64; best.fetch_min(r, Ordering::Relaxed); break; } } else { run = 0; }
                }
                if s % 100 == 0 { eprintln!("  seg {s}/{nseg} upto {} best={} {:.0}s", lo + seg, best.load(Ordering::Relaxed), t0.elapsed().as_secs_f64()); }
            }
        }));
    }
    for h in hs { h.join().unwrap(); }
    if count {
        let mut st = stats.lock().unwrap(); st.sort_by_key(|x| x.0);
        let (mut nz, mut nr, mut lz, mut lr) = (0u64, 0u64, 0f64, 0f64); let mut mark = 1e3f64;
        println!("x  zeros_density  runs_density  log_zero  log_run  run/zero^3");
        for &(sidx, a, b, c, d) in st.iter() { nz += a; nr += b; lz += c; lr += d; let x = ((sidx + 1) * seg).min(max) as f64;
            while x >= mark { let lx = x.ln(); println!("{:.0e} {:.5} {:.6} {:.5} {:.6} {:.3}", x, nz as f64 / x, nr as f64 / x, lz / lx, lr / lx, (nr as f64 / x) / (nz as f64 / x).powi(3)); mark *= 10.0; } }
        return;
    }
    let b = best.load(Ordering::Relaxed);
    if b == u64::MAX { println!("k={k} m={m} zero={:?}: no run up to {max} ({:.0}s)", zero, t0.elapsed().as_secs_f64()); }
    else { println!("k={k} m={m} zero={:?}: first run at r={b} ({:.0}s)", zero, t0.elapsed().as_secs_f64()); }
}
