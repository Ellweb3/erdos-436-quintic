//! Port of scripts/conjecture_b_prime/enum_max.c (same CLI and output, parallel over delta).
//! Enumerate ALL admissible cell sets E in Z/N with |E| = K (K = floor(N/6) - offset) and 0 in E,
//! for every delta in 1..N/2, and classify each one (minimal period t; is u*(E mod t) a cyclic
//! interval for some unit u of Z/t).  Admissible: no a,b,c in E with a+c-2b in {+-d,+-2d}+{-1,0,1}.
//!   enum_max Nmin Nmax [Koffset]
//! Unlike the C version (u128, N <= 127) any N <= 1024 is accepted.
use erdos436_search::{dispatch_w, md, Bs};
use rayon::prelude::*;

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

#[derive(Default)]
struct Out {
    cnt: i64,
    arc: i64,
    u1: i64,
    other: i64,
    ext: i64,
    lines: Vec<String>, // NON-ARC lines, in enumeration order (at most 20 kept)
}

struct En<'a, const W: usize> {
    mk: &'a Masks<W>,
    k: usize,
    off: bool,
    delta: i64,
    s: Vec<usize>,
    o: Out,
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let q = a % b;
        a = b;
        b = q;
    }
    a
}

impl<'a, const W: usize> En<'a, W> {
    fn classify(&mut self) {
        let n = self.mk.n;
        let k = self.k;
        let mut inn = vec![false; n];
        for &x in &self.s[..k] {
            inn[x] = true;
        }
        let mut t = n;
        for p in 1..n {
            if n % p == 0 && (0..n).all(|i| inn[i] == inn[(i + p) % n]) {
                t = p;
                break;
            }
        }
        let r: Vec<bool> = inn[..t].to_vec();
        let ones = r.iter().filter(|&&b| b).count();
        self.o.cnt += 1;
        for u in 1..=t {
            if gcd(u, t) != 1 && t > 1 {
                continue;
            }
            let mut rr = vec![false; t];
            for i in 0..t {
                if r[i] {
                    rr[u * i % t] = true;
                }
            }
            let runs = (0..t).filter(|&i| rr[i] && !rr[(i + t - 1) % t]).count();
            if ones == t || runs <= 1 {
                self.o.arc += 1;
                if u == 1 {
                    self.o.u1 += 1;
                }
                return;
            }
        }
        self.o.other += 1;
        if self.o.lines.len() < 20 {
            let mut l = format!("  NON-ARC N={} delta={} period={} E=", n, self.delta, t);
            for &x in &self.s[..k] {
                l.push_str(&format!("{} ", x));
            }
            self.o.lines.push(l);
        }
    }

    fn extendable(&self) -> bool {
        let n = self.mk.n;
        let k = self.k;
        let mut c = self.mk.full;
        for &x in &self.s[..k] {
            c.clr(x);
        }
        for i in 0..k {
            for j in 0..k {
                c.andnot(&self.mk.m[self.s[i] * n + self.s[j]]);
            }
        }
        while !c.is_empty() {
            let v = c.low();
            c.clr(v);
            if !self.mk.m[v * n + v].get(v) {
                return true;
            }
        }
        false
    }

    fn rec(&mut self, sz: usize, mut c: Bs<W>) {
        let k = self.k;
        let n = self.mk.n;
        if sz == k {
            if self.off {
                self.o.cnt += 1;
                if self.extendable() {
                    self.o.ext += 1;
                } else {
                    self.classify();
                    self.o.cnt -= 1;
                }
            } else {
                self.classify();
            }
            return;
        }
        if sz + c.popc() < k {
            return;
        }
        while !c.is_empty() {
            if sz + c.popc() < k {
                return;
            }
            let v = c.low();
            c.clr(v);
            let mut c2 = c;
            for i in 0..sz {
                c2.andnot(&self.mk.m[self.s[i] * n + v]);
            }
            c2.andnot(&self.mk.m[v * n + v]);
            self.s[sz] = v;
            self.rec(sz + 1, c2);
        }
    }
}

fn one_delta<const W: usize>(n: usize, k: usize, off: bool, d: i64) -> Out {
    let mk = match setup::<W>(n, d) {
        Some(m) => m,
        None => return Out::default(),
    };
    let mut c = mk.full;
    c.clr(0);
    c.andnot(&mk.m[0]);
    let mut e = En { mk: &mk, k, off, delta: d, s: vec![0; k + 1], o: Out::default() };
    e.rec(1, c);
    e.o
}

fn row<const W: usize>(n: usize, k: usize, off: bool) -> Vec<Out> {
    (1..=(n / 2) as i64).into_par_iter().map(|d| one_delta::<W>(n, k, off, d)).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let a: usize = args[1].parse().unwrap();
    let b: usize = args[2].parse().unwrap();
    let off: usize = if args.len() > 3 { args[3].parse().unwrap() } else { 0 };
    for n in a..=b {
        if n / 6 < off + 2 {
            continue;
        }
        let k = n / 6 - off;
        let outs = dispatch_w!(n, row(n, k, off > 0));
        let mut t = Out::default();
        let mut printed = 0;
        for o in outs {
            t.cnt += o.cnt;
            t.arc += o.arc;
            t.u1 += o.u1;
            t.ext += o.ext;
            // C prints a NON-ARC line while the running total of "other" is <= 20
            for l in o.lines {
                if printed < 20 {
                    println!("{}", l);
                    printed += 1;
                }
            }
            t.other += o.other;
        }
        if off > 0 {
            println!(
                "N={} K={} sets={} extendable={} non-extendable-but-dilated-arc={} neither={}",
                n, k, t.cnt, t.ext, t.arc, t.other
            );
        } else {
            println!(
                "N={} K={} sets(with 0, all delta)={} dilated-arc-pullbacks={} (u=1: {}) other={}",
                n, k, t.cnt, t.arc, t.u1, t.other
            );
        }
    }
}
