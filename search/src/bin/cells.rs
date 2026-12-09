//! Port of scripts/problem_b/cells.c (same CLI and output; t= is wall time).
//! Problem B cell sets on Z/N, twists {+-d, +-2d} with rounding slack {-1,0,1}.
//!   cells alpha Nmin Nmax   -- max admissible cell set over all delta (parallel over delta)
//!   cells col N [tlim]      -- balanced 5-colouring by exact cover (parallel over delta)
//! Unlike the C version (u128, N <= 127) any N <= 1024 is accepted.
use erdos436_search::{dispatch_w, md, secs, Bs};
use rayon::prelude::*;
use std::time::Instant;

struct Masks<const W: usize> {
    n: usize,
    m: Vec<Bs<W>>,
    full: Bs<W>,
}

fn setup<const W: usize>(n: usize, delta: i64) -> Option<Masks<W>> {
    let ni = n as i64;
    let mut r: Vec<i64> = Vec::new();
    for d in [delta, -delta, 2 * delta, -2 * delta] {
        for e in -1..=1 {
            let x = md(d + e, ni);
            if !r.contains(&x) {
                r.push(x);
            }
        }
    }
    if r.contains(&0) {
        return None;
    }
    // halves[b] = { s : 2s = b mod N }
    let mut halves: Vec<Vec<usize>> = vec![Vec::new(); n];
    for s in 0..n {
        halves[(2 * s) % n].push(s);
    }
    let mut full = Bs::<W>::zero();
    for i in 0..n {
        full.set(i);
    }
    let mut m = vec![Bs::<W>::zero(); n * n];
    for u in 0..n {
        for v in 0..n {
            let mut b = Bs::<W>::zero();
            let (ui, vi) = (u as i64, v as i64);
            for &t in &r {
                b.set(md(2 * vi - ui + t, ni) as usize);
                b.set(md(2 * ui - vi + t, ni) as usize);
                for &s in &halves[md(ui + vi - t, ni) as usize] {
                    b.set(s);
                }
            }
            m[u * n + v] = b;
        }
    }
    Some(Masks { n, m, full })
}

struct Bb<'a, const W: usize> {
    mk: &'a Masks<W>,
    best: usize,
    s: Vec<usize>,
    nodes: i64,
}

impl<'a, const W: usize> Bb<'a, W> {
    fn bb(&mut self, sz: usize, mut c: Bs<W>) {
        self.nodes += 1;
        if sz > self.best {
            self.best = sz;
        }
        if sz + c.popc() <= self.best {
            return;
        }
        while !c.is_empty() {
            if sz + c.popc() <= self.best {
                return;
            }
            let v = c.low();
            c.clr(v);
            let n = self.mk.n;
            let mut c2 = c;
            for i in 0..sz {
                c2.andnot(&self.mk.m[self.s[i] * n + v]);
            }
            c2.andnot(&self.mk.m[v * n + v]);
            self.s[sz] = v;
            self.bb(sz + 1, c2);
        }
    }
}

fn alpha<const W: usize>(n: usize, delta: i64) -> (usize, i64) {
    let mk = match setup::<W>(n, delta) {
        Some(m) => m,
        None => return (0, 0),
    };
    let mut c = mk.full;
    c.clr(0);
    c.andnot(&mk.m[0]);
    let mut b = Bb { mk: &mk, best: 1, s: vec![0; n + 1], nodes: 0 };
    b.bb(1, c);
    (b.best, b.nodes)
}

fn alpha_row<const W: usize>(n: usize) -> Vec<(usize, i64)> {
    (1..=(n / 2) as i64).into_par_iter().map(|d| alpha::<W>(n, d)).collect()
}

// ---- balanced 5-colouring: exact cover (same search order as cells.c) ----
struct Cover<'a, const W: usize> {
    mk: &'a Masks<W>,
    k: usize,
    s: Vec<usize>,
    classes: Vec<Vec<usize>>,
    t0: Instant,
    tlim: f64,
    timed_out: bool,
}

impl<'a, const W: usize> Cover<'a, W> {
    fn buildset(&mut self, sz: usize, mut c: Bs<W>, uncovered: Bs<W>, ncls: usize) -> bool {
        if secs(self.t0) > self.tlim {
            self.timed_out = true;
            return false;
        }
        let k = self.k;
        if sz == k {
            if self.classes.len() <= ncls {
                self.classes.resize(ncls + 1, Vec::new());
            }
            self.classes[ncls] = self.s[..k].to_vec();
            let mut used = Bs::<W>::zero();
            for i in 0..k {
                used.set(self.s[i]);
            }
            let mut un = uncovered;
            un.andnot(&used);
            return self.cover(un, ncls + 1);
        }
        if sz + c.popc() < k {
            return false;
        }
        let n = self.mk.n;
        while !c.is_empty() {
            if sz + c.popc() < k {
                return false;
            }
            let v = c.low();
            c.clr(v);
            let mut c2 = c;
            for i in 0..sz {
                c2.andnot(&self.mk.m[self.s[i] * n + v]);
            }
            c2.andnot(&self.mk.m[v * n + v]);
            self.s[sz] = v;
            if self.buildset(sz + 1, c2, uncovered, ncls) {
                return true;
            }
            if self.timed_out {
                return false;
            }
        }
        false
    }
    fn cover(&mut self, uncovered: Bs<W>, ncls: usize) -> bool {
        if uncovered.is_empty() {
            return true;
        }
        let v = uncovered.low();
        self.s[0] = v;
        let mut c = uncovered;
        c.clr(v);
        c.andnot(&self.mk.m[v * self.mk.n + v]);
        let save = self.s.clone();
        let r = self.buildset(1, c, uncovered, ncls);
        self.s = save;
        r
    }
}

fn col_one<const W: usize>(n: usize, d: i64, tlim: f64) -> String {
    let mk = match setup::<W>(n, d) {
        Some(m) => m,
        None => return format!("N={} delta={} trivial-infeasible\n", n, d),
    };
    let mut cv = Cover {
        mk: &mk,
        k: n / 5,
        s: vec![0; 129.max(n + 1)],
        classes: Vec::new(),
        t0: Instant::now(),
        tlim,
        timed_out: false,
    };
    let r = cv.cover(mk.full, 0);
    let mut out = format!(
        "N={} delta={} {}\n",
        n,
        d,
        if r { "SOLUTION" } else if cv.timed_out { "timeout" } else { "infeasible" }
    );
    if r {
        for c in 0..5 {
            out += &format!("  class {}:", c);
            for i in 0..cv.k {
                out += &format!(" {}", cv.classes[c][i]);
            }
            out += "\n";
        }
    }
    out
}

fn col_all<const W: usize>(n: usize, tlim: f64) -> Vec<String> {
    (1..=(n / 2) as i64).into_par_iter().map(|d| col_one::<W>(n, d, tlim)).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args[1] == "alpha" {
        let a: usize = args[2].parse().unwrap();
        let b: usize = args[3].parse().unwrap();
        for n in a..=b {
            let t0 = Instant::now();
            let row = dispatch_w!(n, alpha_row(n));
            let (mut bestall, mut bd, mut nd) = (0usize, -1i64, 0i64);
            for (i, &(al, nodes)) in row.iter().enumerate() {
                nd += nodes;
                if al > bestall {
                    bestall = al;
                    bd = i as i64 + 1;
                }
            }
            println!(
                "N={} max_delta alpha={} (delta={})  N/5={:.1} N/6={:.2}  {}  nodes={} t={:.1}s",
                n,
                bestall,
                bd,
                n as f64 / 5.0,
                n as f64 / 6.0,
                if 5 * bestall >= n { "alpha>=N/5" } else { "alpha<N/5" },
                nd,
                secs(t0)
            );
        }
    } else if args[1] == "col" {
        let n: usize = args[2].parse().unwrap();
        let tlim: f64 = if args.len() > 3 { args[3].parse().unwrap() } else { 60.0 };
        for s in dispatch_w!(n, col_all(n, tlim)) {
            print!("{}", s);
        }
    }
}
