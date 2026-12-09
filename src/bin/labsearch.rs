// Search labelings: small primes (≤ B) get labels in Z/5 (all combos, first nonzero normalised to 1),
// every other prime gets label 1. Score = first r with m consecutive zero labels (capped).
// Usage: labsearch k=5 m=3 B=17 cap=1e8 top=20
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
fn main() {
    let mut a = HashMap::new();
    for s in std::env::args().skip(1) { if let Some((k, v)) = s.split_once('=') { a.insert(k.to_string(), v.to_string()); } }
    let g = |k: &str, d: f64| a.get(k).map(|v| v.parse::<f64>().unwrap()).unwrap_or(d) as u64;
    let k = g("k", 5.0) as u8; let m = g("m", 3.0) as usize; let bnd = g("B", 17.0) as usize; let cap = g("cap", 1e8) as usize; let top = g("top", 20.0) as usize;
    let small: Vec<usize> = (2..=bnd).filter(|&i| (2..i).all(|d| i % d != 0)).collect();
    let s = small.len();
    // per n: packed exponents (mod k) of small primes, and count (mod k) of other prime factors
    let lim = cap + m;
    let mut rem: Vec<u32> = (0..=lim as u32).collect();
    let mut ex: Vec<[u8; 12]> = vec![[0u8; 12]; lim + 1];
    let mut other = vec![0u8; lim + 1];
    for (j, &p) in small.iter().enumerate() { let mut x = p; while x <= lim { while rem[x] % p as u32 == 0 { rem[x] /= p as u32; ex[x][j] += 1; } x += p; } }
    for j in 0..=lim { for t in 0..s { ex[j][t] %= k; } }
    // remaining part: count prime factors via spf sieve on rem values
    let sq = (lim as f64).sqrt() as usize + 1;
    let mut comp = vec![false; sq + 1];
    for p in 2..=sq { if comp[p] { continue; } let mut q = p * p; while q <= sq { comp[q] = true; q += p; }
        if p <= bnd { continue; }
        let mut x = p; while x <= lim { while rem[x] % p as u32 == 0 { rem[x] /= p as u32; other[x] += 1; } x += p; } }
    for x in 1..=lim { if rem[x] > 1 { other[x] += 1; } other[x] %= k; }
    eprintln!("prep done: small={small:?}");
    let total = (k as usize).pow(s as u32);
    let ex = Arc::new(ex); let other = Arc::new(other);
    let next = Arc::new(AtomicUsize::new(0)); let res: Arc<Mutex<Vec<(usize, Vec<u8>)>>> = Arc::new(Mutex::new(vec![]));
    let mut hs = vec![];
    for _ in 0..10 {
        let (ex, other, next, res, small) = (ex.clone(), other.clone(), next.clone(), res.clone(), small.clone());
        hs.push(thread::spawn(move || { loop {
            let c = next.fetch_add(1, Ordering::Relaxed); if c >= total { break; }
            let mut lab = vec![0u8; small.len()]; let mut x = c; for j in 0..small.len() { lab[j] = (x % k as usize) as u8; x /= k as usize; }
            if let Some(f) = lab.iter().find(|&&v| v != 0) { if *f != 1 { continue; } }
            let mut run = 0; let mut r = cap + 1;
            for n in 1..=lim { let mut v = other[n] as u32; for j in 0..small.len() { v += ex[n][j] as u32 * lab[j] as u32; }
                if v % k as u32 == 0 { run += 1; if run >= m { r = n + 1 - m; break; } } else { run = 0; } }
            let mut rs = res.lock().unwrap(); rs.push((r, lab)); if rs.len() > 4 * top { rs.sort_by(|a, b| b.0.cmp(&a.0)); rs.truncate(top); }
        } }));
    }
    for h in hs { h.join().unwrap(); }
    let mut rs = res.lock().unwrap(); rs.sort_by(|a, b| b.0.cmp(&a.0));
    for (r, lab) in rs.iter().take(top) {
        let d: Vec<String> = small.iter().zip(lab).map(|(p, v)| format!("{p}:{v}")).collect();
        println!("r={}{}  {}", if *r > cap { ">" } else { "" }, r.min(&cap), d.join(" "));
    }
}
