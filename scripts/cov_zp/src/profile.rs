//! docs/cov_zp.md numerics.  For every A in Z/p, 0 in A, |A| >= kmin, admissible at {1,2}
//! (no x+w-2y in {1,2}), with S = A+A, B = 2.A, s = p-2k-|S| (slack), R = #maximal runs of S
//! of step 1, and M = max_{r!=0} |hat 1_A(r)|:
//!   checks Lemma 2 (k <= R <= k+s, i.e. |S|+R+k <= p) on every set (prints violations),
//!   checks Lemma 3 (M >= k^2/(p-k)) on every set,
//!   reports per k: #sets, min M/k, min (|S|+R-4k), min s, max s.
//!   profile p kmin
use erdos436_search::{dispatch_w, md, Acc, Adm};

struct St { p: i64, cnt: Vec<i64>, minm: Vec<f64>, minsr: Vec<i64>, mins: Vec<i64>, maxs: Vec<i64>, viol: i64, cs: Vec<f64>, sn: Vec<f64> }
impl Acc for St {
    fn fresh(&self) -> Self {
        let n = self.cnt.len();
        St { p: self.p, cnt: vec![0; n], minm: vec![1e9; n], minsr: vec![1 << 40; n], mins: vec![1 << 40; n], maxs: vec![-(1 << 40); n], viol: 0, cs: self.cs.clone(), sn: self.sn.clone() }
    }
    fn visit(&mut self, a: &[i64]) {
        let p = self.p; let pu = p as usize; let k = a.len();
        let mut s = vec![false; pu];
        for &x in a { for &y in a { s[md(x + y, p) as usize] = true; } }
        let ss = s.iter().filter(|&&b| b).count() as i64;
        let mut runs = 0i64;
        for z in 0..pu { if s[z] && !s[(z + 1) % pu] { runs += 1; } }
        // sanity: admissibility and B right ends
        for &y in a { let b = md(2 * y, p) as usize; if s[(b + 1) % pu] || s[(b + 2) % pu] { self.viol += 1000; } }
        let kk = k as i64;
        let slack = p - 2 * kk - ss;
        if !(runs >= kk && runs <= kk + slack) { self.viol += 1; }
        let mut m = 0f64;
        for r in 1..pu {
            let (mut re, mut im) = (0f64, 0f64);
            for &x in a { let i = ((r as i64 * x) % p) as usize; re += self.cs[i]; im += self.sn[i]; }
            m = m.max((re * re + im * im).sqrt());
        }
        if m < (kk * kk) as f64 / (p - kk) as f64 - 1e-9 { self.viol += 1_000_000; }
        self.cnt[k] += 1;
        self.minm[k] = self.minm[k].min(m / kk as f64);
        self.minsr[k] = self.minsr[k].min(ss + runs - 4 * kk);
        self.mins[k] = self.mins[k].min(slack);
        self.maxs[k] = self.maxs[k].max(slack);
    }
    fn merge(&mut self, o: Self) {
        for i in 0..self.cnt.len() {
            self.cnt[i] += o.cnt[i];
            self.minm[i] = self.minm[i].min(o.minm[i]);
            self.minsr[i] = self.minsr[i].min(o.minsr[i]);
            self.mins[i] = self.mins[i].min(o.mins[i]);
            self.maxs[i] = self.maxs[i].max(o.maxs[i]);
        }
        self.viol += o.viol;
    }
}

fn run<const W: usize>(adm: &Adm, kmin: usize, proto: &St) -> St { adm.search::<W, St>(kmin, proto).1 }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p: usize = args[1].parse().unwrap();
    let kmin: usize = args[2].parse().unwrap();
    let adm = Adm::new(p, 1);
    let tau = 2.0 * std::f64::consts::PI / p as f64;
    let cs: Vec<f64> = (0..p).map(|i| (tau * i as f64).cos()).collect();
    let sn: Vec<f64> = (0..p).map(|i| (tau * i as f64).sin()).collect();
    let proto = St { p: p as i64, cnt: vec![0; p + 2], minm: vec![], minsr: vec![], mins: vec![], maxs: vec![], viol: 0, cs, sn }.fresh();
    let st = dispatch_w!(p, run(&adm, kmin, &proto));
    println!("p={} violations={}", p, st.viol);
    for k in kmin..st.cnt.len() {
        if st.cnt[k] != 0 {
            let kk = k as f64;
            println!("p={} k={} sets={} minM/k={:.4} bound mu/(1-mu)={:.4} min(|S|+R-4k)={} slack s in [{},{}]",
                p, k, st.cnt[k], st.minm[k], kk / (p as f64 - kk), st.minsr[k], st.mins[k], st.maxs[k]);
        }
    }
}
