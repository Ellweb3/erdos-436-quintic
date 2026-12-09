//! Port of scripts/problem_b/cells2d.c (same CLI and output; t= is wall time).
//! Single-set Problem B on (Z/N1) x (Z/N2), twists D in {+-d, +-2d} with slack {-1,0,1}^2.
//!   cells2d N1 N2      (parallel over d; any N1*N2 <= 1024, no -DW needed)
use erdos436_search::{dispatch_w, md, secs, Bs};
use rayon::prelude::*;
use std::time::Instant;

fn alpha_d<const W: usize>(n1: usize, n2: usize, d1: i64, d2: i64) -> Option<(usize, i64)> {
    let (a1, a2) = (n1 as i64, n2 as i64);
    let nc = n1 * n2;
    let id = |x: i64, y: i64| (md(x, a1) * a2 + md(y, a2)) as usize;
    let mut r: Vec<(i64, i64)> = Vec::new();
    let dx = [d1, -d1, 2 * d1, -2 * d1];
    let dy = [d2, -d2, 2 * d2, -2 * d2];
    for a in 0..4 {
        for ex in -1..=1 {
            for ey in -1..=1 {
                let t = (md(dx[a] + ex, a1), md(dy[a] + ey, a2));
                if !r.contains(&t) {
                    r.push(t);
                }
            }
        }
    }
    if r.contains(&(0, 0)) {
        return None;
    }
    let mut hx: Vec<Vec<i64>> = vec![Vec::new(); n1];
    for s in 0..n1 {
        hx[(2 * s) % n1].push(s as i64);
    }
    let mut hy: Vec<Vec<i64>> = vec![Vec::new(); n2];
    for s in 0..n2 {
        hy[(2 * s) % n2].push(s as i64);
    }
    let mut m = vec![Bs::<W>::zero(); nc * nc];
    for u in 0..nc {
        for v in 0..nc {
            let mut b = Bs::<W>::zero();
            let (ux, uy, vx, vy) = ((u / n2) as i64, (u % n2) as i64, (v / n2) as i64, (v % n2) as i64);
            for &(rx, ry) in &r {
                b.set(id(2 * vx - ux + rx, 2 * vy - uy + ry));
                b.set(id(2 * ux - vx + rx, 2 * uy - vy + ry));
                for &sx in &hx[md(ux + vx - rx, a1) as usize] {
                    for &sy in &hy[md(uy + vy - ry, a2) as usize] {
                        b.set(id(sx, sy));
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
    let mut st = St { m: &m, nc, best: 1, s: vec![0; nc + 1], nodes: 0 };
    st.bb(1, c);
    Some((st.best, st.nodes))
}

struct St<'a, const W: usize> {
    m: &'a [Bs<W>],
    nc: usize,
    best: usize,
    s: Vec<usize>,
    nodes: i64,
}
impl<'a, const W: usize> St<'a, W> {
    fn bb(&mut self, sz: usize, mut c: Bs<W>) {
        self.nodes += 1;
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
            }
            c2.andnot(&self.m[v * self.nc + v]);
            self.s[sz] = v;
            self.bb(sz + 1, c2);
        }
    }
}

fn run<const W: usize>(n1: usize, n2: usize, ds: &[(i64, i64)]) -> Vec<Option<(usize, i64)>> {
    ds.par_iter().map(|&(d1, d2)| alpha_d::<W>(n1, n2, d1, d2)).collect()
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
    let (a1, a2) = (n1 as i64, n2 as i64);
    let mut ds = Vec::new();
    for d1 in 0..a1 {
        for d2 in 0..a2 {
            if d1 > a1 - d1 || ((d1 == a1 - d1 || d1 == 0) && d2 > a2 - d2) {
                continue;
            }
            ds.push((d1, d2));
        }
    }
    let t0 = Instant::now();
    let res = dispatch_w!(nc, run(n1, n2, &ds));
    let (mut ball, mut b1, mut b2, mut nd) = (0usize, -1i64, -1i64, 0i64);
    for (i, r) in res.iter().enumerate() {
        if let Some((best, nodes)) = *r {
            nd += nodes;
            if best > ball {
                ball = best;
                b1 = ds[i].0;
                b2 = ds[i].1;
            }
        }
    }
    println!(
        "N1={} N2={} cells={} alpha={} at d=({},{})  cells/5={:.2} cells/6={:.2} {} nodes={} t={:.1}s",
        n1, n2, nc, ball, b1, b2, nc as f64 / 5.0, nc as f64 / 6.0,
        if 5 * ball >= nc { "ALPHA>=CELLS/5" } else { "alpha<cells/5" }, nd, secs(t0)
    );
}
