//! Port of scripts/admissible_3k4/enum_near.c (same CLI and output). Enumerates admissible A in
//! Z/p (T={+-1,+-2}, 0 in A, |A| >= kmin) and histograms (k, |2A|, shortest covering AP).
//! Enumeration in parallel over the two top levels; p <= 1024.
//!   enum_near p kmin
use erdos436_search::{dispatch_w, md, Acc, Adm};
use std::collections::BTreeMap;

struct H {
    p: i64,
    inv: Vec<i64>,
    hist: BTreeMap<(usize, usize, i64), i64>,
}
impl Acc for H {
    fn fresh(&self) -> Self {
        H { p: self.p, inv: self.inv.clone(), hist: BTreeMap::new() }
    }
    fn visit(&mut self, a: &[i64]) {
        let p = self.p;
        let k = a.len();
        let mut s = vec![false; p as usize];
        for i in 0..k {
            for j in i..k {
                s[md(a[i] + a[j], p) as usize] = true;
            }
        }
        let sc = s.iter().filter(|&&x| x).count();
        let mut l = p;
        let mut m = vec![false; p as usize];
        for q in 1..=(p - 1) / 2 {
            let inv = self.inv[q as usize];
            m.iter_mut().for_each(|x| *x = false);
            for &x in a {
                m[(x * inv % p) as usize] = true;
            }
            let (mut maxgap, mut first, mut prev) = (0i64, -1i64, -1i64);
            for i in 0..p {
                if m[i as usize] {
                    if first < 0 {
                        first = i;
                    } else if i - prev > maxgap {
                        maxgap = i - prev;
                    }
                    prev = i;
                }
            }
            let g = first + p - prev;
            if g > maxgap {
                maxgap = g;
            }
            l = l.min(p - maxgap + 1);
        }
        *self.hist.entry((k, sc, l)).or_insert(0) += 1;
    }
    fn merge(&mut self, o: Self) {
        for (key, v) in o.hist {
            *self.hist.entry(key).or_insert(0) += v;
        }
    }
}

fn run<const W: usize>(adm: &Adm, kmin: usize, proto: &H) -> H {
    adm.search::<W, H>(kmin, proto).1
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p: usize = args[1].parse().unwrap();
    let kmin: usize = args[2].parse().unwrap();
    let pi = p as i64;
    let mut inv = vec![0i64; p];
    for q in 1..pi {
        inv[q as usize] = (1..pi).find(|&x| q * x % pi == 1).unwrap();
    }
    let adm = Adm::new(p, 0);
    let proto = H { p: pi, inv, hist: BTreeMap::new() };
    let h = dispatch_w!(p, run(&adm, kmin.max(1), &proto));
    for (&(k, s, l), &c) in &h.hist {
        let (k, s) = (k as i64, s as i64);
        println!(
            "p={} k={} |2A|={} (2k+r, r={}) minAPcover={} (k+r+1={}) count={}{}",
            p, k, s, s - 2 * k, l, s - k + 1, c,
            if s <= 3 * k - 4 { "" } else { "  [|2A|>3k-4]" }
        );
    }
}
