//! Port of scripts/freiman_circle/zp_check.c (same CLI and output). Exhaustive check over all
//! A in Z/p with |A| = k and {0,1} in A (p <= 64). Parallel over the two smallest further elements.
//!   zp_check p k
use rayon::prelude::*;

struct Ctx {
    p: usize,
    k: usize,
    full: u64,
    inv: Vec<usize>,
}

#[derive(Default, Clone, Copy)]
struct Cnt {
    nsets: i64,
    conj_hyp: i64,
    conj_fail: i64,
    adm: i64,
    adm_big: i64,
    adm_big_3k4: i64,
    adm_big_concl: i64,
}
impl Cnt {
    fn add(mut self, o: Cnt) -> Cnt {
        self.nsets += o.nsets;
        self.conj_hyp += o.conj_hyp;
        self.conj_fail += o.conj_fail;
        self.adm += o.adm;
        self.adm_big += o.adm_big;
        self.adm_big_3k4 += o.adm_big_3k4;
        self.adm_big_concl += o.adm_big_concl;
        self
    }
}

impl Ctx {
    fn rot(&self, m: u64, s: i64) -> u64 {
        let s = s.rem_euclid(self.p as i64) as u32;
        if s == 0 {
            return m;
        }
        ((m << s) | (m >> (self.p as u32 - s))) & self.full
    }
    fn dil(&self, m: u64, u: usize) -> u64 {
        let mut r = 0u64;
        for i in 0..self.p {
            if m >> i & 1 == 1 {
                r |= 1u64 << (i * u % self.p);
            }
        }
        r
    }
    fn cover(&self, m: u64) -> usize {
        let p = self.p;
        let pts: Vec<usize> = (0..p).filter(|&i| m >> i & 1 == 1).collect();
        let n = pts.len();
        if n == 0 {
            return 0;
        }
        let mut maxgap = 0;
        for i in 0..n {
            let g = if i + 1 < n { pts[i + 1] } else { pts[0] + p } - pts[i];
            maxgap = maxgap.max(g);
        }
        p - maxgap + 1
    }
    fn longest_run(&self, m: u64) -> usize {
        if m == self.full {
            return self.p;
        }
        let (mut best, mut cur) = (0, 0);
        for t in 0..2 * self.p {
            if m >> (t % self.p) & 1 == 1 {
                cur += 1;
                best = best.max(cur);
            } else {
                cur = 0;
            }
        }
        best.min(self.p)
    }
    fn conclusion(&self, a: u64, s2: u64, r: i64) -> bool {
        let k = self.k as i64;
        (1..self.p).any(|q| {
            let u = self.inv[q];
            self.cover(self.dil(a, u)) as i64 <= k + r + 1 && self.longest_run(self.dil(s2, u)) as i64 >= 2 * k - 1
        })
    }
    fn one(&self, a: u64, c: &mut Cnt) {
        let (p, k) = (self.p, self.k as i64);
        c.nsets += 1;
        let mut s2 = 0u64;
        for i in 0..p {
            if a >> i & 1 == 1 {
                s2 |= self.rot(a, i as i64);
            }
        }
        let n2 = s2.count_ones() as i64;
        let r = n2 - 2 * k;
        if s2 != self.full && n2 <= 3 * k - 4 && n2 <= p as i64 - r - 4 {
            c.conj_hyp += 1;
            if !self.conclusion(a, s2, r) {
                c.conj_fail += 1;
            }
        }
        let mut sig = 0u64;
        for b in 0..p {
            if a >> b & 1 == 1 {
                sig |= self.rot(s2, -(2 * b as i64));
            }
        }
        let ok = (1..p).any(|d| sig >> d & 1 == 0 && sig >> ((2 * d) % p) & 1 == 0);
        if ok {
            c.adm += 1;
            if 6 * k > p as i64 + 3 {
                c.adm_big += 1;
                if n2 <= 3 * k - 4 {
                    c.adm_big_3k4 += 1;
                    if self.conclusion(a, s2, r) {
                        c.adm_big_concl += 1;
                    }
                }
            }
        }
    }
}

/// all r-combinations of lo..hi (exclusive) in lexicographic order
fn combos(lo: usize, hi: usize, r: usize, mut f: impl FnMut(&[usize])) {
    if r == 0 {
        f(&[]);
        return;
    }
    if hi < lo + r {
        return;
    }
    let mut idx: Vec<usize> = (lo..lo + r).collect();
    loop {
        f(&idx);
        let mut i = r as isize - 1;
        while i >= 0 && idx[i as usize] == hi - r + i as usize {
            i -= 1;
        }
        if i < 0 {
            break;
        }
        let i = i as usize;
        idx[i] += 1;
        for j in i + 1..r {
            idx[j] = idx[j - 1] + 1;
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p: usize = args[1].parse().unwrap();
    let k: usize = args[2].parse().unwrap();
    let full = if p == 64 { !0u64 } else { (1u64 << p) - 1 };
    let mut inv = vec![0usize; p];
    for q in 1..p {
        inv[q] = (1..p).find(|&x| q * x % p == 1).unwrap_or(usize::MAX);
    }
    let ctx = Ctx { p, k, full, inv };
    let m = k - 2;
    let l = m.min(2);
    let mut prefixes: Vec<Vec<usize>> = Vec::new();
    combos(2, p, l, |c| prefixes.push(c.to_vec()));
    let tot = prefixes
        .par_iter()
        .map(|pre| {
            let mut c = Cnt::default();
            let base: u64 = 3 | pre.iter().fold(0u64, |acc, &i| acc | 1u64 << i);
            let lo = pre.last().map_or(2, |&x| x + 1);
            combos(lo, p, m - l, |rest| {
                let a = rest.iter().fold(base, |acc, &i| acc | 1u64 << i);
                ctx.one(a, &mut c);
            });
            c
        })
        .reduce(Cnt::default, Cnt::add);
    println!(
        "p={} k={} sets={} | conj: hyp={} FAIL={} | adm={} adm(6k>p+3)={} of which |2A|<=3k-4: {}, satisfying 3k-4 conclusion: {}",
        p, k, tot.nsets, tot.conj_hyp, tot.conj_fail, tot.adm, tot.adm_big, tot.adm_big_3k4, tot.adm_big_concl
    );
}
