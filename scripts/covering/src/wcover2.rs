//! Two-twist covering test (docs/covering.md).  For every A in Z/p with 0 in A, |A| >= kmin,
//! admissible at T = {1,2} only (no x+w-2y in {1,2}), let W = A+A-2.A and, for q != 0,
//!   b(q) = max{b : q*j in W for 1<=j<=b},  a(q) = max{a : -q*j in W for 1<=j<=a}.
//! Lemma 2 of covering.md: 1,2 not in W  =>  min(a+2b, 2a+b) <= p-3 for every q.
//! Prints per k: #sets, min over A of C(A) := max_q min(a+2b,2a+b), compared with 6k-6
//! (arc value) and 5k (the 1/5 threshold), and min over A of the symmetric radius
//! t(A) = max_q min(a,b).
//!   wcover2 p kmin
use erdos436_search::{dispatch_w, md, Acc, Adm};

struct St { p: i64, cnt: Vec<i64>, minc: Vec<i64>, mint: Vec<i64>, arg: Vec<Vec<i64>> }
impl Acc for St {
    fn fresh(&self) -> Self {
        let n = self.cnt.len();
        St { p: self.p, cnt: vec![0; n], minc: vec![1 << 40; n], mint: vec![1 << 40; n], arg: vec![vec![]; n] }
    }
    fn visit(&mut self, a: &[i64]) {
        let p = self.p;
        let mut w = vec![false; p as usize];
        for &x in a { for &y in a { for &z in a { w[md(x + y - 2 * z, p) as usize] = true; } } }
        let (mut bestc, mut bestt) = (0i64, 0i64);
        for q in 1..p {
            let mut b = 0i64;
            while b < p - 1 && w[md(q * (b + 1), p) as usize] { b += 1; }
            let mut aa = 0i64;
            while aa < p - 1 && w[md(-q * (aa + 1), p) as usize] { aa += 1; }
            bestc = bestc.max((aa + 2 * b).min(2 * aa + b));
            bestt = bestt.max(aa.min(b));
        }
        let k = a.len();
        self.cnt[k] += 1;
        if bestc < self.minc[k] { self.minc[k] = bestc; self.arg[k] = a.to_vec(); }
        self.mint[k] = self.mint[k].min(bestt);
    }
    fn merge(&mut self, o: Self) {
        for i in 0..self.cnt.len() {
            self.cnt[i] += o.cnt[i];
            if o.minc[i] < self.minc[i] { self.minc[i] = o.minc[i]; self.arg[i] = o.arg[i].clone(); }
            self.mint[i] = self.mint[i].min(o.mint[i]);
        }
    }
}

fn run<const W: usize>(adm: &Adm, kmin: usize, proto: &St) -> St { adm.search::<W, St>(kmin, proto).1 }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p: usize = args[1].parse().unwrap();
    let kmin: usize = args[2].parse().unwrap();
    let adm = Adm::new(p, 1);
    let proto = St { p: p as i64, cnt: vec![0; p + 2], minc: vec![], mint: vec![], arg: vec![] }.fresh();
    let st = dispatch_w!(p, run(&adm, kmin, &proto));
    for k in kmin..st.cnt.len() {
        if st.cnt[k] != 0 {
            let kk = k as i64;
            println!("p={} k={} sets={} minC={} 6k-6={} 5k={} C/k={:.3} min_tsym={} (2k-2={}) argmin={:?}",
                p, k, st.cnt[k], st.minc[k], 6 * kk - 6, 5 * kk, st.minc[k] as f64 / kk as f64, st.mint[k], 2 * kk - 2, st.arg[k]);
        }
    }
}
