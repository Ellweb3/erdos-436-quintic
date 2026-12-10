//! Pair problems P2 / P2sym of docs/non_ld.md (fibre-varying multiplicative Bohr models).
//!
//! Cells of Z/N (resolution 1/N on the circle), exact slack criterion: three cells i, j, k carry a
//! solution of x + w = 2y (x in cell i, y in cell j, w in cell k) iff i + k - 2j in {-1, 0, 1} mod N.
//!
//! A pair (A, B) of cell sets is admissible for
//!   P2    : no triple with midpoint j in A and endpoint types {A,B} or {B,B};
//!   P2sym : additionally no triple with midpoint in B and endpoint types {B,A} or {A,A}
//!           (= all six non-constant patterns of LD*(3,1)).
//! Usage:
//!   pairp2 N p2|sym single K          does an admissible pair with |A| >= K, |B| >= K exist?
//!   pairp2 N p2|sym maxmin            largest K (prints witness)
//!   pairp2 Nlo Nhi p2|sym scan        maxmin for every N in [Nlo, Nhi]
//!   pairp2 N p2|sym colour [k=5]      two balanced k-colourings c1, c2 of Z/N, every colour class pair admissible
use rayon::prelude::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

type B = u128;
#[inline]
fn bit(k: usize) -> B {
    1u128 << k
}

#[derive(Clone, Copy)]
struct St {
    a: B,
    b: B,
    na: B, // cells that may not be A
    nb: B, // cells that may not be B
}

struct Pr {
    n: usize,
    sym: bool,
}

impl Pr {
    #[inline]
    fn md(&self, x: i64) -> usize {
        x.rem_euclid(self.n as i64) as usize
    }
    /// marks forced on the other endpoint, given midpoint type (0=A,1=B) and endpoint type
    /// returns (forbid A, forbid B)
    #[inline]
    fn rule(&self, mid: u8, end: u8) -> (bool, bool) {
        match (mid, end) {
            (0, 0) => (false, true),
            (0, 1) => (true, true),
            (1, 1) if self.sym => (true, false),
            (1, 0) if self.sym => (true, true),
            _ => (false, false),
        }
    }
    /// assign cell t to type ty (0=A, 1=B); returns None on conflict
    fn assign(&self, s: &St, t: usize, ty: u8) -> Option<St> {
        let mut s = *s;
        if ty == 0 {
            if s.na & bit(t) != 0 {
                return None;
            }
            s.a |= bit(t);
        } else {
            if s.nb & bit(t) != 0 {
                return None;
            }
            s.b |= bit(t);
        }
        let n = self.n;
        let ti = t as i64;
        // (a) t as midpoint
        if ty == 0 || self.sym {
            for i in 0..n {
                let et = if s.a & bit(i) != 0 {
                    0
                } else if s.b & bit(i) != 0 {
                    1
                } else {
                    continue;
                };
                let (fa, fb) = self.rule(ty, et);
                for e in -1..=1i64 {
                    let k = self.md(2 * ti - i as i64 + e);
                    if fa {
                        s.na |= bit(k);
                    }
                    if fb {
                        s.nb |= bit(k);
                    }
                }
            }
        }
        // (b) t as endpoint, midpoint j already assigned (j = t covered by (a))
        for j in 0..n {
            let mt = if s.a & bit(j) != 0 {
                0
            } else if s.b & bit(j) != 0 {
                1
            } else {
                continue;
            };
            let (fa, fb) = self.rule(mt, ty);
            if !fa && !fb {
                continue;
            }
            for e in -1..=1i64 {
                let k = self.md(2 * j as i64 - ti + e);
                if fa {
                    s.na |= bit(k);
                }
                if fb {
                    s.nb |= bit(k);
                }
            }
        }
        if s.a & s.na != 0 || s.b & s.nb != 0 {
            return None;
        }
        Some(s)
    }
}

fn dfs(p: &Pr, s: St, t: usize, k: usize, stop: &AtomicBool, out: &mut Option<St>) -> bool {
    if stop.load(Ordering::Relaxed) {
        return false;
    }
    let n = p.n;
    let ca = s.a.count_ones() as usize;
    let cb = s.b.count_ones() as usize;
    if ca >= k && cb >= k {
        *out = Some(s);
        return true;
    }
    if t >= n {
        return false;
    }
    let rest: B = if t == 0 { B::MAX >> (128 - n) } else { (B::MAX >> (128 - n)) & !((1u128 << t) - 1) };
    let pa = (rest & !s.na).count_ones() as usize;
    let pb = (rest & !s.nb).count_ones() as usize;
    let pab = (rest & !(s.na & s.nb)).count_ones() as usize;
    if ca + pa < k || cb + pb < k || ca + cb + pab < 2 * k {
        return false;
    }
    for ty in [0u8, 1u8] {
        if let Some(s2) = p.assign(&s, t, ty) {
            if dfs(p, s2, t + 1, k, stop, out) {
                return true;
            }
        }
    }
    dfs(p, s, t + 1, k, stop, out)
}

/// exists admissible pair with |A|,|B| >= k ? (cell 0 in A or in B, by translation invariance)
fn exists(p: &Pr, k: usize) -> Option<St> {
    let n = p.n;
    let s0 = St { a: 0, b: 0, na: 0, nb: 0 };
    // split: cell 0 type, then cells 1..=D assignments, in parallel
    let d = 9.min(n - 1);
    let mut fr: Vec<(St, usize)> = Vec::new();
    for ty in [0u8, 1u8] {
        if !p.sym && ty == 1 {
            // P2 is not symmetric in A,B; B containing cell 0 is a separate case
        }
        if let Some(s) = p.assign(&s0, 0, ty) {
            fr.push((s, 1));
        }
    }
    for _ in 0..d {
        let mut nf = Vec::new();
        for (s, t) in fr {
            for ty in [0u8, 1u8] {
                if let Some(s2) = p.assign(&s, t, ty) {
                    nf.push((s2, t + 1));
                }
            }
            nf.push((s, t + 1));
        }
        fr = nf;
    }
    let stop = AtomicBool::new(false);
    fr.par_iter().find_map_any(|&(s, t)| {
        let mut out = None;
        if dfs(p, s, t, k, &stop, &mut out) {
            stop.store(true, Ordering::Relaxed);
            out
        } else {
            None
        }
    })
}

fn verify(p: &Pr, s: &St) -> bool {
    let n = p.n as i64;
    let ty = |c: i64| -> Option<u8> {
        let c = c.rem_euclid(n) as usize;
        if s.a & bit(c) != 0 {
            Some(0)
        } else if s.b & bit(c) != 0 {
            Some(1)
        } else {
            None
        }
    };
    if s.a & s.b != 0 {
        return false;
    }
    for i in 0..n {
        for j in 0..n {
            for e in -1..=1 {
                let k = 2 * j - i + e;
                if let (Some(ti), Some(tj), Some(tk)) = (ty(i), ty(j), ty(k)) {
                    let bad = if tj == 0 {
                        ti == 1 || tk == 1
                    } else {
                        p.sym && (ti == 0 || tk == 0)
                    };
                    if bad {
                        return false;
                    }
                }
            }
        }
    }
    true
}

fn show(n: usize, s: &St) -> String {
    (0..n)
        .map(|c| if s.a & bit(c) != 0 { 'A' } else if s.b & bit(c) != 0 { 'B' } else { '.' })
        .collect()
}

fn maxmin(p: &Pr) -> (usize, Option<St>) {
    let mut best = 0;
    let mut wit = None;
    let mut k = 1;
    while 2 * k <= p.n {
        match exists(p, k) {
            Some(s) => {
                assert!(verify(p, &s), "witness fails verification");
                best = k;
                wit = Some(s);
                k += 1;
            }
            None => break,
        }
    }
    (best, wit)
}

// ---------------- balanced colouring pairs ----------------

#[derive(Clone)]
struct CS {
    st: Vec<St>, // per colour
    cnt1: Vec<usize>,
    cnt2: Vec<usize>,
}

fn col_dfs(p: &Pr, kc: usize, c: &CS, t: usize, stop: &AtomicBool, out: &mut Option<CS>) -> bool {
    if stop.load(Ordering::Relaxed) {
        return false;
    }
    let n = p.n;
    if t == n {
        *out = Some(c.clone());
        return true;
    }
    let q = n / kc;
    for c1 in 0..kc {
        if c.cnt1[c1] >= q {
            continue;
        }
        // symmetry: colours used in c1 appear in increasing order of first use
        if c1 > 0 && c.cnt1[c1 - 1] == 0 {
            break;
        }
        for c2 in 0..kc {
            if c2 == c1 || c.cnt2[c2] >= q {
                continue;
            }
            let mut ok = true;
            let mut c3 = c.clone();
            // cell t: in A of colour c1, in B of colour c2
            match p.assign(&c3.st[c1], t, 0) {
                Some(s) => c3.st[c1] = s,
                None => ok = false,
            }
            if ok {
                match p.assign(&c3.st[c2], t, 1) {
                    Some(s) => c3.st[c2] = s,
                    None => ok = false,
                }
            }
            if !ok {
                continue;
            }
            // feasibility: every colour must still be able to reach q in A and in B
            let rest: B = (B::MAX >> (128 - n)) & !((1u128 << (t + 1)) - 1);
            let mut feas = true;
            for col in 0..kc {
                let s = &c3.st[col];
                let ca = s.a.count_ones() as usize;
                let cb = s.b.count_ones() as usize;
                if ca + ((rest & !s.na).count_ones() as usize) < q || cb + ((rest & !s.nb).count_ones() as usize) < q {
                    feas = false;
                    break;
                }
            }
            if !feas {
                continue;
            }
            c3.cnt1[c1] += 1;
            c3.cnt2[c2] += 1;
            if col_dfs(p, kc, &c3, t + 1, stop, out) {
                return true;
            }
        }
    }
    false
}

fn colour(p: &Pr, kc: usize) -> Option<CS> {
    let n = p.n;
    assert!(n % kc == 0);
    let e = St { a: 0, b: 0, na: 0, nb: 0 };
    let c0 = CS { st: vec![e; kc], cnt1: vec![0; kc], cnt2: vec![0; kc] };
    // frontier over first few cells (sequentially generated, then parallel)
    let mut fr = vec![(c0, 0usize)];
    let depth = 3.min(n);
    for _ in 0..depth {
        let mut nf = Vec::new();
        for (c, t) in fr {
            let q = n / kc;
            for c1 in 0..kc {
                if c.cnt1[c1] >= q || (c1 > 0 && c.cnt1[c1 - 1] == 0) {
                    continue;
                }
                for c2 in 0..kc {
                    if c2 == c1 || c.cnt2[c2] >= q {
                        continue;
                    }
                    let mut c3 = c.clone();
                    if let Some(s) = p.assign(&c3.st[c1], t, 0) {
                        c3.st[c1] = s;
                    } else {
                        continue;
                    }
                    if let Some(s) = p.assign(&c3.st[c2], t, 1) {
                        c3.st[c2] = s;
                    } else {
                        continue;
                    }
                    c3.cnt1[c1] += 1;
                    c3.cnt2[c2] += 1;
                    nf.push((c3, t + 1));
                }
            }
        }
        fr = nf;
    }
    let stop = AtomicBool::new(false);
    fr.par_iter().find_map_any(|(c, t)| {
        let mut out = None;
        if col_dfs(p, kc, c, *t, &stop, &mut out) {
            stop.store(true, Ordering::Relaxed);
            out
        } else {
            None
        }
    })
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = Instant::now();
    if a.len() >= 5 && a[4] == "scan" {
        let (lo, hi): (usize, usize) = (a[1].parse().unwrap(), a[2].parse().unwrap());
        let sym = a[3] == "sym";
        for n in lo..=hi {
            let p = Pr { n, sym };
            let t1 = Instant::now();
            let (k, w) = maxmin(&p);
            println!(
                "N={} mode={} maxmin={} floor(N/6)={} N/5={:.1} t={:.1}s {}",
                n,
                a[3],
                k,
                n / 6,
                n as f64 / 5.0,
                t1.elapsed().as_secs_f64(),
                w.map(|s| show(n, &s)).unwrap_or_default()
            );
        }
        return;
    }
    let n: usize = a[1].parse().unwrap();
    assert!(n >= 3 && n <= 127);
    let p = Pr { n, sym: a[2] == "sym" };
    match a[3].as_str() {
        "single" => {
            let k: usize = a[4].parse().unwrap();
            let r = exists(&p, k);
            println!("N={} mode={} K={} -> {} t={:.1}s", n, a[2], k, if r.is_some() { "SAT" } else { "UNSAT" }, t0.elapsed().as_secs_f64());
            if let Some(s) = r {
                assert!(verify(&p, &s));
                println!("{}", show(n, &s));
            }
        }
        "maxmin" => {
            let (k, w) = maxmin(&p);
            println!("N={} mode={} maxmin={} t={:.1}s", n, a[2], k, t0.elapsed().as_secs_f64());
            if let Some(s) = w {
                println!("{}", show(n, &s));
            }
        }
        "colour" => {
            let kc: usize = a.get(4).map(|x| x.trim_start_matches("k=").parse().unwrap()).unwrap_or(5);
            let r = colour(&p, kc);
            println!("N={} mode={} colours={} -> {} t={:.1}s", n, a[2], kc, if r.is_some() { "SAT" } else { "UNSAT" }, t0.elapsed().as_secs_f64());
            if let Some(c) = r {
                for col in 0..kc {
                    assert!(verify(&p, &c.st[col]));
                }
                let c1: String = (0..n).map(|t| (0..kc).find(|&x| c.st[x].a & bit(t) != 0).map(|x| char::from(b'0' + x as u8)).unwrap()).collect();
                let c2: String = (0..n).map(|t| (0..kc).find(|&x| c.st[x].b & bit(t) != 0).map(|x| char::from(b'0' + x as u8)).unwrap()).collect();
                println!("c1 {}\nc2 {}", c1, c2);
            }
        }
        _ => panic!("bad mode"),
    }
}
