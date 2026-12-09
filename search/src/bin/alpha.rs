//! Port of scripts/ld_families/alpha.c (same CLI and output; t= is wall time).
//! Largest admissible cell set on Z/N1 x Z/N2 for an arbitrary twist set T (19 patterns).
//!   alpha N1 N2 half | halfall        (T = {d,2d} for every d != 0; parallel over d)
//!   alpha N1 N2 list t1x t1y t2x t2y ...
use erdos436_search::{dispatch_w, md, secs, Bs};
use rayon::prelude::*;
use std::time::Instant;

/// sol[ci][b] = { t in Z/n : c*t = b mod n } for c = CS[ci]
const CS: [i64; 4] = [-2, -1, 1, 2];
fn sol_table(n: usize) -> Vec<Vec<Vec<i64>>> {
    let ni = n as i64;
    CS.iter()
        .map(|&c| {
            let mut v: Vec<Vec<i64>> = vec![Vec::new(); n];
            for t in 0..ni {
                v[md(c * t, ni) as usize].push(t);
            }
            v
        })
        .collect()
}

fn alpha_t<const W: usize>(n1: usize, n2: usize, tx: &[i64], ty: &[i64]) -> usize {
    let (a1, a2) = (n1 as i64, n2 as i64);
    let nc = n1 * n2;
    let mut r: Vec<(i64, i64)> = Vec::new();
    for a in 0..tx.len() {
        for ex in -1..=1i64 {
            for ey in -1..=1i64 {
                if n1 == 1 && ex != 0 {
                    continue;
                }
                let t = (md(tx[a] + ex, a1), md(ty[a] + ey, a2));
                if !r.contains(&t) {
                    r.push(t);
                }
            }
        }
    }
    if r.contains(&(0, 0)) {
        return 0;
    }
    let (sx, sy) = (sol_table(n1), sol_table(n2));
    // patterns (px,py,pw) in {0=u,1=v,2=t}^3 containing t, with coefficient c of t != 0
    let mut pats = Vec::new();
    for px in 0..3 {
        for py in 0..3 {
            for pw in 0..3 {
                if px != 2 && py != 2 && pw != 2 {
                    continue;
                }
                let c = (px == 2) as i64 + (pw == 2) as i64 - 2 * (py == 2) as i64;
                if c == 0 {
                    continue;
                }
                pats.push((px, py, pw, CS.iter().position(|&x| x == c).unwrap()));
            }
        }
    }
    let mut m = vec![Bs::<W>::zero(); nc * nc];
    for u in 0..nc {
        for v in 0..nc {
            let mut b = Bs::<W>::zero();
            let x = [(u / n2) as i64, (v / n2) as i64, 0];
            let y = [(u % n2) as i64, (v % n2) as i64, 0];
            for &(px, py, pw, ci) in &pats {
                let (mut rx, mut ry) = (0i64, 0i64);
                if px != 2 {
                    rx += x[px];
                    ry += y[px];
                }
                if pw != 2 {
                    rx += x[pw];
                    ry += y[pw];
                }
                if py != 2 {
                    rx -= 2 * x[py];
                    ry -= 2 * y[py];
                }
                for &(tx_, ty_) in &r {
                    for &i in &sx[ci][md(tx_ - rx, a1) as usize] {
                        for &j in &sy[ci][md(ty_ - ry, a2) as usize] {
                            b.set(i as usize * n2 + j as usize);
                        }
                    }
                }
            }
            m[u * nc + v] = b;
        }
    }
    let mut c = Bs::<W>::zero();
    for k in 1..nc {
        c.set(k);
    }
    c.andnot(&m[0]);
    let mut st = St { m: &m, nc, best: 1, s: vec![0; nc + 1] };
    st.bb(1, c);
    st.best
}

struct St<'a, const W: usize> {
    m: &'a [Bs<W>],
    nc: usize,
    best: usize,
    s: Vec<usize>,
}
impl<'a, const W: usize> St<'a, W> {
    fn bb(&mut self, sz: usize, mut c: Bs<W>) {
        if sz > self.best {
            self.best = sz;
        }
        while !c.is_empty() {
            if sz + c.popc() <= self.best {
                return;
            }
            let v = c.low();
            c.clr(v);
            let mut c2 = c;
            for i in 0..sz {
                c2.andnot(&self.m[self.s[i] * self.nc + v]);
                c2.andnot(&self.m[v * self.nc + self.s[i]]);
            }
            c2.andnot(&self.m[v * self.nc + v]);
            self.s[sz] = v;
            self.bb(sz + 1, c2);
        }
    }
}

fn half<const W: usize>(n1: usize, n2: usize, ds: &[(i64, i64)]) -> Vec<usize> {
    ds.par_iter()
        .map(|&(d1, d2)| alpha_t::<W>(n1, n2, &[d1, 2 * d1], &[d2, 2 * d2]))
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let n1: usize = args[1].parse().unwrap();
    let n2: usize = args[2].parse().unwrap();
    let nc = n1 * n2;
    if nc > 1024 {
        println!("too big");
        std::process::exit(1);
    }
    if args[3] == "half" || args[3] == "halfall" {
        let all = args[3] == "halfall";
        let t0 = Instant::now();
        let mut ds = Vec::new();
        for d1 in 0..n1 as i64 {
            for d2 in 0..n2 as i64 {
                if d1 != 0 || d2 != 0 {
                    ds.push((d1, d2));
                }
            }
        }
        let res = dispatch_w!(nc, half(n1, n2, &ds));
        let (mut ball, mut b1, mut b2) = (0usize, -1i64, -1i64);
        for (i, &a) in res.iter().enumerate() {
            if all {
                println!("d=({},{}) alpha={}", ds[i].0, ds[i].1, a);
            }
            if a > ball {
                ball = a;
                b1 = ds[i].0;
                b2 = ds[i].1;
            }
        }
        println!(
            "N1={} N2={} cells={} half-twist alpha={} at d=({},{}) cells/5={:.2} cells/6={:.2} {} t={:.1}s",
            n1, n2, nc, ball, b1, b2, nc as f64 / 5.0, nc as f64 / 6.0,
            if 5 * ball >= nc { "ALPHA>=CELLS/5" } else { "alpha<cells/5" }, secs(t0)
        );
    } else {
        let nt = (args.len() - 4) / 2;
        let tx: Vec<i64> = (0..nt).map(|i| args[4 + 2 * i].parse().unwrap()).collect();
        let ty: Vec<i64> = (0..nt).map(|i| args[5 + 2 * i].parse().unwrap()).collect();
        println!("{}", dispatch_w!(nc, alpha_t(n1, n2, &tx, &ty)));
    }
}
