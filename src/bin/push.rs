// Greedy "push the first run" local search for Λ(k,m) lower bounds.
// Labels a_q ∈ Z/k for every prime q ≤ cap+m. label(n) = Σ v_q(n)·a_q mod k. Run = m consecutive zero labels.
// Start: zero set Z gets 0, every other prime gets 1. Repeatedly take the first run r0 and try changing the label of
// one prime dividing a member; accept the change that moves the first run furthest. Writes the best labeling found.
// Usage: push k=5 m=3 cap=4e8 zero=2,5,7,11,13,17 steps=100000 minq=2 out=runs/best.txt
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::time::Instant;

struct S { k: u8, m: usize, cap: usize, spf: Vec<u32>, a: Vec<u8>, lab: Vec<u8>, bits: Vec<u64> }
impl S {
    fn vq(&self, mut n: usize, q: usize) -> u32 { let mut e = 0; while n % q == 0 { n /= q; e += 1; } e }
    fn run_at(&self, r: usize) -> bool { r >= 1 && r + self.m - 1 <= self.cap + self.m - 1 && (r..r + self.m).all(|i| self.lab[i] == 0) }
    fn setbit(&mut self, r: usize) { let b = self.run_at(r); let w = r / 64; let o = r % 64; if b { self.bits[w] |= 1 << o } else { self.bits[w] &= !(1 << o) } }
    fn apply(&mut self, q: usize, newv: u8) {
        let k = self.k as u32; let d = (newv as u32 + k - self.a[q] as u32) % k; if d == 0 { return; }
        self.a[q] = newv; let lim = self.cap + self.m - 1;
        let mut n = q; while n <= lim { let e = self.vq(n, q) % k; if e != 0 { self.lab[n] = ((self.lab[n] as u32 + d * e) % k) as u8;
            for r in n.saturating_sub(self.m - 1).max(1)..=n.min(self.cap) { self.setbit(r); } } n += q; }
    }
    fn first(&self) -> usize { for (w, &x) in self.bits.iter().enumerate() { if x != 0 { return w * 64 + x.trailing_zeros() as usize; } } usize::MAX }
}

fn main() {
    let mut a = HashMap::new();
    for s in std::env::args().skip(1) { if let Some((k, v)) = s.split_once('=') { a.insert(k.to_string(), v.to_string()); } }
    let g = |k: &str, d: f64| a.get(k).map(|v| v.parse::<f64>().unwrap()).unwrap_or(d) as u64;
    let k = g("k", 5.0) as u8; let m = g("m", 3.0) as usize; let cap = g("cap", 4e8) as usize; let steps = g("steps", 1e5) as usize;
    let minq = g("minq", 2.0) as usize;
    let out = a.get("out").cloned().unwrap_or("runs/best.txt".into());
    let zero: HashSet<usize> = a.get("zero").map(|s| s.split(',').filter(|x| !x.is_empty()).map(|x| x.parse().unwrap()).collect()).unwrap_or_default();
    let init: Vec<(usize, u8)> = a.get("init").map(|s| s.split(',').filter(|x| !x.is_empty()).map(|x| { let (p, v) = x.split_once(':').unwrap(); (p.parse().unwrap(), v.parse().unwrap()) }).collect()).unwrap_or_default();
    let t0 = Instant::now();
    let lim = cap + m - 1;
    let mut spf = vec![0u32; lim + 1];
    for i in 2..=lim { if spf[i] == 0 { spf[i] = i as u32; if i * i <= lim { let mut j = i * i; while j <= lim { if spf[j] == 0 { spf[j] = i as u32; } j += i; } } } }
    let mut av = vec![0u8; lim + 1];
    for q in 2..=lim { if spf[q] as usize == q && !zero.contains(&q) { av[q] = 1; } }
    for &(p, v) in &init { av[p] = v; }
    let mut lab = vec![0u8; lim + 1];
    for n in 2..=lim { let p = spf[n] as usize; lab[n] = (lab[n / p] + av[p]) % k; }
    let mut s = S { k, m, cap, spf, a: av, lab, bits: vec![0u64; cap / 64 + 2] };
    for r in 1..=cap { s.setbit(r); }
    let mut cur = s.first();
    eprintln!("init first run r={cur} ({:.0}s)", t0.elapsed().as_secs_f64());
    let mut best = cur; let mut tabu: HashMap<usize, usize> = HashMap::new();
    for step in 0..steps {
        if cur == usize::MAX { println!("no run up to cap={cap}"); break; }
        // candidate primes dividing the members of the first run
        let mut cands: Vec<usize> = vec![];
        for n in cur..cur + m { let mut x = n; while x > 1 { let p = s.spf[x] as usize; while x % p == 0 { x /= p; }
            if p >= minq && s.vq(n, p) % k as u32 != 0 && !cands.contains(&p) { cands.push(p); } } }
        let mut bestmove: Option<(usize, u8, usize)> = None;
        for &q in &cands {
            if tabu.get(&q).map_or(false, |&t| t > step) { continue; }
            let old = s.a[q];
            for v in 0..k { if v == old { continue; }
                s.apply(q, v); let f = s.first(); s.apply(q, old);
                if bestmove.map_or(true, |b| f > b.2) { bestmove = Some((q, v, f)); } }
        }
        let Some((q, v, f)) = bestmove else { eprintln!("stuck: all candidates tabu"); break; };
        s.apply(q, v); tabu.insert(q, step + 7); cur = f;
        if cur > best { best = cur;
            let mut fh = std::fs::File::create(&out).unwrap();
            writeln!(fh, "# k={k} m={m} first run r={best}; labels differing from default (zero-set->0, others->1):").unwrap();
            for p in 2..=cap.min(best + m) { if s.spf[p] as usize == p { let def = if zero.contains(&p) { 0 } else { 1 }; if s.a[p] != def { write!(fh, "{p}:{} ", s.a[p]).unwrap(); } } }
            writeln!(fh).unwrap();
        }
        if step % 50 == 0 || cur == best { eprintln!("step {step}: q={q}->{v} first={cur} best={best} ({:.0}s)", t0.elapsed().as_secs_f64()); }
    }
    println!("best first run r={best}");
}
