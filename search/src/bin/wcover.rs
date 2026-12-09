//! Port of scripts/admissible_3k4/wcover.c (same CLI and output). For every admissible A in Z/p
//! (T={+-1,+-2}, 0 in A, |A| >= kmin): t(A) = max_q max{t : q*[-t,t] in A+A-2.A}; per-k minima.
//! Enumeration in parallel over the two top levels; p <= 1024.
//!   wcover p kmin
use erdos436_search::{dispatch_w, md, Acc, Adm};

struct St {
    p: i64,
    cnt: Vec<i64>,
    mint: Vec<i64>,
}
impl Acc for St {
    fn fresh(&self) -> Self {
        let n = self.cnt.len();
        St { p: self.p, cnt: vec![0; n], mint: vec![1 << 20; n] }
    }
    fn visit(&mut self, a: &[i64]) {
        let p = self.p;
        let mut w = vec![false; p as usize];
        for &x in a {
            for &y in a {
                for &z in a {
                    w[md(x + y - 2 * z, p) as usize] = true;
                }
            }
        }
        let mut best = 0;
        for q in 1..=(p - 1) / 2 {
            let mut t = 0i64;
            while t < p / 2 && w[(q * (t + 1) % p) as usize] && w[((p - q * (t + 1) % p) % p) as usize] {
                t += 1;
            }
            best = best.max(t);
        }
        let k = a.len();
        self.cnt[k] += 1;
        self.mint[k] = self.mint[k].min(best);
    }
    fn merge(&mut self, o: Self) {
        for i in 0..self.cnt.len() {
            self.cnt[i] += o.cnt[i];
            self.mint[i] = self.mint[i].min(o.mint[i]);
        }
    }
}

fn run<const W: usize>(adm: &Adm, kmin: usize, proto: &St) -> St {
    adm.search::<W, St>(kmin, proto).1
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p: usize = args[1].parse().unwrap();
    let kmin: usize = args[2].parse().unwrap();
    let adm = Adm::new(p, 0);
    let proto = St { p: p as i64, cnt: vec![0; p + 2], mint: vec![] }.fresh();
    let st = dispatch_w!(p, run(&adm, kmin, &proto));
    for i in kmin..st.cnt.len() {
        if st.cnt[i] != 0 {
            let i2 = 2 * i as i64 - 2;
            println!(
                "p={} k={} sets={} min t(A)={}  2k-2={}  min(t-(2k-2))={}",
                p, i, st.cnt[i], st.mint[i], i2, st.mint[i] - i2
            );
        }
    }
}
