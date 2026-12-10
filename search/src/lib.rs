//! Shared pieces of the Rust ports of the exact searches:
//! fixed-width bitsets, a word-count dispatcher, and the Z/p admissible-set enumerator
//! (used by maxadm, maxadm_big, wcover, enum_near).

use rayon::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Fixed-width bitset of `64*W` bits.
#[derive(Clone, Copy)]
pub struct Bs<const W: usize>(pub [u64; W]);

impl<const W: usize> Bs<W> {
    #[inline]
    pub fn zero() -> Self {
        Bs([0; W])
    }
    #[inline]
    pub fn set(&mut self, k: usize) {
        self.0[k >> 6] |= 1u64 << (k & 63);
    }
    #[inline]
    pub fn clr(&mut self, k: usize) {
        self.0[k >> 6] &= !(1u64 << (k & 63));
    }
    #[inline]
    pub fn get(&self, k: usize) -> bool {
        self.0[k >> 6] >> (k & 63) & 1 == 1
    }
    #[inline]
    pub fn popc(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|&w| w == 0)
    }
    #[inline]
    pub fn low(&self) -> usize {
        for (i, &w) in self.0.iter().enumerate() {
            if w != 0 {
                return 64 * i + w.trailing_zeros() as usize;
            }
        }
        usize::MAX
    }
    #[inline]
    pub fn andnot(&mut self, o: &Self) {
        for i in 0..W {
            self.0[i] &= !o.0[i];
        }
    }
    #[inline]
    pub fn and(&self, o: &Self) -> Self {
        let mut r = *self;
        for i in 0..W {
            r.0[i] &= o.0[i];
        }
        r
    }
    /// popcount of the bits with index >= k
    #[inline]
    pub fn count_from(&self, k: usize) -> usize {
        let wi = k >> 6;
        let mut s = (self.0[wi] >> (k & 63)).count_ones() as usize;
        for i in wi + 1..W {
            s += self.0[i].count_ones() as usize;
        }
        s
    }
}

/// Call `$f::<W>(args)` with the smallest supported word count W such that 64*W >= $n.
#[macro_export]
macro_rules! dispatch_w {
    ($n:expr, $f:ident ( $($a:expr),* )) => {{
        let n: usize = $n;
        match (n + 63) / 64 {
            0 | 1 => $f::<1>($($a),*),
            2 => $f::<2>($($a),*),
            3 | 4 => $f::<4>($($a),*),
            5..=8 => $f::<8>($($a),*),
            9..=16 => $f::<16>($($a),*),
            _ => panic!("size {} too big (max 1024)", n),
        }
    }};
}

#[inline]
pub fn md(a: i64, n: i64) -> i64 {
    a.rem_euclid(n)
}

/// Wall-clock seconds since `t0` (the C programs print CPU time of a single thread).
pub fn secs(t0: std::time::Instant) -> f64 {
    t0.elapsed().as_secs_f64()
}

// ---------------------------------------------------------------------------------------------
// Z/p admissible sets: no x,y,w in A (repetition allowed) with x + w - 2y in T.
// ---------------------------------------------------------------------------------------------

/// Number of top levels of the Adm search that are explored in parallel (env ADM_PAR_DEPTH,
/// default 2). Deeper splitting fixes load imbalance on large p; results do not depend on it.
fn par_depth() -> usize {
    static D: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *D.get_or_init(|| std::env::var("ADM_PAR_DEPTH").ok().and_then(|v| v.parse().ok()).unwrap_or(2))
}

pub struct Adm {
    pub p: usize,
    h: i64,
    pub t: Vec<i64>,
    forb: Vec<bool>,
    /// verify admissibility of every visited set (triples through the newest element)
    pub check: bool,
}

/// Per-thread statistics collected at every visited set with |A| >= kmin.
pub trait Acc: Send + Sync {
    /// an empty accumulator with the same parameters
    fn fresh(&self) -> Self;
    fn visit(&mut self, a: &[i64]);
    fn merge(&mut self, o: Self);
}

/// No statistics (pure maximum search).
pub struct NoAcc;
impl Acc for NoAcc {
    fn fresh(&self) -> Self {
        NoAcc
    }
    fn visit(&mut self, _: &[i64]) {}
    fn merge(&mut self, _: Self) {}
}

impl Adm {
    /// mode 0: T = {1,2,-1,-2}; mode 1: T = {1,2}
    pub fn new(p: usize, mode: i32) -> Self {
        let t: Vec<i64> = if mode == 0 { vec![1, 2, -1, -2] } else { vec![1, 2] };
        let mut forb = vec![false; p];
        for &x in &t {
            forb[md(x, p as i64) as usize] = true;
        }
        Adm { p, h: (p as i64 + 1) / 2, t, forb, check: false }
    }
    #[inline]
    fn b(&self, x: i64) -> usize {
        md(x, self.p as i64) as usize
    }
    /// all triples of `a` that use the last element avoid T
    pub fn admissible_last(&self, a: &[i64]) -> bool {
        let n = a.len();
        let z = a[n - 1];
        let p = self.p as i64;
        for i in 0..n {
            for j in 0..n {
                let s = a[i] + a[j];
                if self.forb[md(s - 2 * z, p) as usize] {
                    return false;
                }
                if i == n - 1 || j == n - 1 {
                    for &l in a {
                        if self.forb[md(s - 2 * l, p) as usize] {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }
    /// candidates for A = {0}: z with {0,z} admissible
    pub fn initial<const W: usize>(&self) -> Bs<W> {
        let mut c = Bs::<W>::zero();
        for z in 1..self.p {
            if self.admissible_last(&[0, z as i64]) {
                c.set(z);
            }
        }
        c
    }
    /// maxadm.c's incremental candidate filter; `a` already ends with the new element z
    #[inline]
    pub fn extend<const W: usize>(&self, a: &[i64], c: &Bs<W>) -> Bs<W> {
        let mut n = *c;
        let z = *a.last().unwrap();
        let (h, p) = (self.h, self.p as i64);
        for &x in a {
            for &t in &self.t {
                n.clr(self.b(t + 2 * z - x));
                n.clr(self.b(t + 2 * x - z));
                n.clr(self.b(h * (z + x - t) % p));
                n.clr(self.b(z + t));
                n.clr(self.b(z - t));
            }
        }
        for &t in &self.t {
            n.clr(self.b(h * md(t, p) % p + z));
        }
        n.clr(z as usize);
        n
    }

    /// Enumerate admissible A with 0 = min A, elements added in increasing order.
    /// kmin == 0: maximum search (prune k + #candidates <= best).
    /// kmin > 0 : visit every admissible A with |A| >= kmin (prune k + #candidates < kmin).
    /// Returns (best, merged accumulator). The two top levels are explored in parallel.
    pub fn search<const W: usize, A: Acc>(&self, kmin: usize, proto: &A) -> (usize, A) {
        let best = AtomicUsize::new(0);
        let c = self.initial::<W>();
        let mut a = vec![0i64];
        let mut acc = proto.fresh();
        self.node::<W, A>(&mut a, c, 0, kmin, &best, &mut acc);
        (best.load(Ordering::Relaxed), acc)
    }

    fn node<const W: usize, A: Acc>(
        &self,
        a: &mut Vec<i64>,
        c: Bs<W>,
        last: usize,
        kmin: usize,
        best: &AtomicUsize,
        acc: &mut A,
    ) {
        if self.check && !self.admissible_last(a) {
            println!("BUG: inadmissible set");
            std::process::exit(1);
        }
        let k = a.len();
        if k > best.load(Ordering::Relaxed) {
            best.fetch_max(k, Ordering::Relaxed);
        }
        if kmin > 0 && k >= kmin {
            acc.visit(a);
        }
        let bound_ok = |rem: usize| {
            if kmin == 0 {
                k + rem > best.load(Ordering::Relaxed)
            } else {
                k + rem >= kmin
            }
        };
        if k <= par_depth() {
            let mut cands = Vec::new();
            for z in last + 1..self.p {
                if c.get(z) {
                    if kmin > 0 && !bound_ok(c.count_from(z)) {
                        break;
                    }
                    cands.push(z);
                }
            }
            let proto = acc.fresh();
            let r = cands
                .par_iter()
                .map(|&z| {
                    let mut acc2 = proto.fresh();
                    if bound_ok(c.count_from(z)) {
                        let mut a2 = a.clone();
                        a2.push(z as i64);
                        let n = self.extend(&a2, &c);
                        self.node::<W, A>(&mut a2, n, z, kmin, best, &mut acc2);
                    }
                    acc2
                })
                .reduce(|| proto.fresh(), |mut x, y| {
                    x.merge(y);
                    x
                });
            acc.merge(r);
            return;
        }
        for z in last + 1..self.p {
            if !c.get(z) {
                continue;
            }
            if !bound_ok(c.count_from(z)) {
                return;
            }
            a.push(z as i64);
            let n = self.extend(a, &c);
            self.node::<W, A>(a, n, z, kmin, best, acc);
            a.pop();
        }
    }
}
