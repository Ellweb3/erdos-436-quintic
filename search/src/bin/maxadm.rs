//! Port of scripts/admissible_3k4/maxadm.c (same CLI and output).
//! Branch and bound for admissible A in Z/p: no x,y,w in A with x+w-2y in T.
//!   maxadm p [mode] [kmin]   mode 0: T={+-1,+-2}, mode 1: T={1,2}
//! Accepts any p <= 1024 (C: p < 128). Two top levels run in parallel; with kmin = 0 the
//! bound uses a shared best, so only max|A| (the printed value) is guaranteed identical.
//! Every visited set is re-checked for admissibility (triples through the newest element;
//! the parent was checked already), as the C version's full check() does.
use erdos436_search::{dispatch_w, md, Acc, Adm};

#[derive(Clone)]
struct Stats {
    p: i64,
    t: Vec<i64>,
    cnt: Vec<i64>,
    mn_r: Vec<i64>,
    mn_g: Vec<i64>,
    mn_u: Vec<i64>,
}
impl Stats {
    fn fresh_sized(&self, n: usize) -> Self {
        Stats { cnt: vec![0; n], ..self.clone() }.fresh()
    }
}

impl Acc for Stats {
    fn fresh(&self) -> Self {
        let n = self.cnt.len();
        Stats { p: self.p, t: self.t.clone(), cnt: vec![0; n], mn_r: vec![1 << 20; n], mn_g: vec![1 << 20; n], mn_u: vec![1 << 20; n] }
    }
    fn visit(&mut self, a: &[i64]) {
        let p = self.p;
        let k = a.len();
        let mut s = vec![false; p as usize];
        let mut g = vec![false; p as usize];
        for i in 0..k {
            for j in i..k {
                s[md(a[i] + a[j], p) as usize] = true;
            }
            for &t in &self.t {
                g[md(2 * a[i] + t, p) as usize] = true;
            }
        }
        if (0..p as usize).any(|i| s[i] && g[i]) {
            println!("BUG: not disjoint");
            std::process::exit(1);
        }
        let sc = s.iter().filter(|&&x| x).count() as i64;
        let gc = g.iter().filter(|&&x| x).count() as i64;
        let k = k as i64;
        let ku = k as usize;
        self.cnt[ku] += 1;
        self.mn_r[ku] = self.mn_r[ku].min(sc - 2 * k);
        self.mn_g[ku] = self.mn_g[ku].min(gc - 4 * k);
        self.mn_u[ku] = self.mn_u[ku].min(sc + gc - 6 * k);
    }
    fn merge(&mut self, o: Self) {
        for i in 0..self.cnt.len() {
            self.cnt[i] += o.cnt[i];
            self.mn_r[i] = self.mn_r[i].min(o.mn_r[i]);
            self.mn_g[i] = self.mn_g[i].min(o.mn_g[i]);
            self.mn_u[i] = self.mn_u[i].min(o.mn_u[i]);
        }
    }
}

fn run<const W: usize>(adm: &Adm, kmin: usize) -> (usize, Stats) {
    let proto = Stats { p: adm.p as i64, t: adm.t.clone(), cnt: vec![], mn_r: vec![], mn_g: vec![], mn_u: vec![] };
    adm.search::<W, Stats>(kmin, &proto.fresh_sized(adm.p + 2))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p: usize = args[1].parse().unwrap();
    let mode: i32 = if args.len() > 2 { args[2].parse().unwrap() } else { 0 };
    let kmin: usize = if args.len() > 3 { args[3].parse().unwrap() } else { 0 };
    let mut adm = Adm::new(p, mode);
    adm.check = true;
    let (best, st) = dispatch_w!(p, run(&adm, kmin));
    println!(
        "p={} mode={} max|A|={}  floor((p+3)/6)={}  p/5={:.2}",
        p, mode, best, (p + 3) / 6, p as f64 / 5.0
    );
    let nt = adm.t.len();
    if kmin > 0 {
        for i in kmin..=best {
            println!(
                "  k={} sets(x k)={}  min(|2A|-2k)={}  min(|2.A+T|-{}k)={}  min(|2A|+|2.A+T|-{}k)={}",
                i, st.cnt[i], st.mn_r[i], nt, st.mn_g[i], nt + 2, st.mn_u[i]
            );
        }
    }
}
