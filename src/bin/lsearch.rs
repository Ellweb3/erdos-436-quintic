// In-process local search that pushes the first run of m=3 consecutive zero labels (k=5) beyond a record.
// Replaces the Python driver of scripts/lookahead.py (one full firsttrip sieve per evaluation) by
// incremental evaluation against a precomputed table:
//   * colour c(n) = Σ v_p(n)·lab(p) mod 5 for every n ≤ N is stored in a nibble table (segmented sieve, threads);
//   * the list of all runs r ≤ N of the current labelling is kept;
//   * relabelling a set S of primes changes c(n) only at multiples of q ∈ S, so the first run of the new
//     labelling is min(first old run not broken by S, first window containing a multiple of some q ∈ S that is
//     all-zero after the change). Cost ≈ Σ_{q∈S} F/q table reads, with early exit.
// Search: beam search over move sets (relabel a prime factor of the current first run, then of the next one, ...)
// up to depth D; the first move set whose first run exceeds the current one is accepted and applied to the table.
// When stuck, the search widens (beam W ×4, depth +1) up to wmax/dmax, then applies a random plateau kick.
// Other modes (mode=...):
//   walk   — min-conflicts walk (WalkSAT style) on the runs below the best first run; see walk(). Options qmin noise
//            tenure restart cap maxconf slack large greedy seed.
//   repair — depth-first repair of the runs created when the current first run is broken; see repair().
//   diag   — print Δ(#runs below the first run) for every relabelling of a prime factor of the first run.
// Every accepted move is checked: the run list after applying it must agree with the incremental evaluation.
// Usage: lsearch in=runs/greedy_state.json [labels=verify/labels_record.txt] N=8e9 threads=7 depth=3 beam=64
//                dmax=5 wmax=4096 budget=21600 out=runs/lsearch_state.json log=runs/lsearch.log
//        lsearch mode=walk in=runs/lsearch/lsearch_start.json N=8e9 threads=7 budget=17000 out=... log=...
//        lsearch labels=verify/labels_record_2770035192.txt N=3e9 check=1    (build the table and print the first run only)
//        lsearch labels=verify/labels_record_2770035192.txt N=3e9 moves=346601:0,691:0   (incremental eval vs. applied table)
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

const K: u32 = 5;
const SEG: u64 = 1 << 24; // even, so every segment owns whole bytes of the nibble table

struct Tab { n: u64, t: Vec<u8> }
impl Tab {
    #[inline] fn col(&self, x: u64) -> u32 { ((self.t[(x >> 1) as usize] >> ((x & 1) << 2)) & 15) as u32 }
    #[inline] fn set(&mut self, x: u64, c: u32) { let i = (x >> 1) as usize; let s = (x & 1) << 2; self.t[i] = (self.t[i] & !(15u8 << s)) | ((c as u8) << s); }
    // colour after adding delta·v_q(x) for every (q, delta) in s
    #[inline] fn ncol(&self, x: u64, s: &[(u64, u32)]) -> u32 {
        let mut c = self.col(x);
        for &(q, d) in s { if x % q == 0 { let mut y = x / q; let mut e = 1; while y % q == 0 { y /= q; e += 1; } c += e * d; } }
        c % K
    }
    #[inline] fn zrun(&self, r: u64, s: &[(u64, u32)]) -> bool { r >= 1 && self.ncol(r, s) == 0 && self.ncol(r + 1, s) == 0 && self.ncol(r + 2, s) == 0 }
}

fn primes_upto(n: u64) -> Vec<u64> {
    let n = n as usize; let mut comp = vec![false; n + 1]; let mut p = vec![];
    for i in 2..=n { if !comp[i] { p.push(i as u64); let mut j = i * i; while j <= n { comp[j] = true; j += i; } } }
    p
}

fn lab_of(lab: &HashMap<u64, u32>, p: u64) -> u32 { *lab.get(&p).unwrap_or(&1) }

// Nibble table of colours for 0..=N+2 (colour of 0 is set to 1 so that it never starts a run).
fn build(lab: &HashMap<u64, u32>, nmax: u64, threads: usize) -> Tab {
    let top = nmax + 3; let nseg = (top + SEG - 1) / SEG;
    let mut t = vec![0u8; (nseg * SEG / 2) as usize];
    let primes = primes_upto(((nseg * SEG) as f64).sqrt() as u64 + 2);
    let plab: Vec<u32> = primes.iter().map(|&p| lab_of(lab, p)).collect();
    let maxl = lab.keys().copied().max().unwrap_or(0);
    let chunks: Mutex<Vec<(u64, &mut [u8])>> = Mutex::new(t.chunks_mut((SEG / 2) as usize).enumerate().map(|(i, c)| (i as u64, c)).collect());
    std::thread::scope(|sc| {
        for _ in 0..threads {
            sc.spawn(|| {
                let mut rem = vec![0u64; SEG as usize]; let mut cnt = vec![0u8; SEG as usize];
                loop {
                    let job = chunks.lock().unwrap().pop(); let Some((s, out)) = job else { break };
                    let lo = s * SEG; let hi = lo + SEG;
                    for i in 0..SEG as usize { rem[i] = lo + i as u64; cnt[i] = 0; }
                    for (pi, &p) in primes.iter().enumerate() {
                        if p * p >= hi { break; }
                        let lp = plab[pi]; let mut x = ((lo + p - 1) / p).max(1) * p;
                        while x < hi { let i = (x - lo) as usize; let mut e = 0u32; while rem[i] % p == 0 { rem[i] /= p; e += 1; }
                            cnt[i] = ((cnt[i] as u32 + e * lp) % K) as u8; x += p; }
                    }
                    for i in 0..SEG as usize {
                        let mut c = cnt[i] as u32; let r = rem[i];
                        if r > 1 { c += if r <= maxl { lab_of(lab, r) } else { 1 }; }
                        if lo + i as u64 == 0 { c = 1; }
                        let c = (c % K) as u8; if i & 1 == 0 { out[i >> 1] = c; } else { out[i >> 1] |= c << 4; }
                    }
                }
            });
        }
    });
    Tab { n: nmax, t }
}

fn all_runs(tab: &Tab, threads: usize) -> Vec<u64> {
    let nseg = (tab.n + SEG - 1) / SEG; let next = AtomicUsize::new(0); let out = Mutex::new(vec![]);
    std::thread::scope(|sc| { for _ in 0..threads { sc.spawn(|| { let mut v = vec![]; loop {
        let s = next.fetch_add(1, Ordering::Relaxed) as u64; if s >= nseg { break; }
        let (lo, hi) = ((s * SEG).max(1), ((s + 1) * SEG).min(tab.n + 1));
        for r in lo..hi { if tab.zrun(r, &[]) { v.push(r); } } }
        out.lock().unwrap().extend(v); }); } });
    let mut v = out.into_inner().unwrap(); v.sort_unstable(); v
}

// First run of the labelling changed by s (deltas), or tab.n+1 if none ≤ N.
fn eval(tab: &Tab, runs: &[u64], s: &[(u64, u32)]) -> u64 {
    let mut b = tab.n + 1;
    for &r in runs { if tab.zrun(r, s) { b = r; break; } }
    for &(q, _) in s {
        let mut m = q;
        while m < b + 2 {
            if tab.ncol(m, s) == 0 {
                let lo = if m > 2 { m - 2 } else { 1 };
                let mut hit = false;
                for st in lo..=m { if st >= b { break; } if tab.zrun(st, s) { b = st; hit = true; break; } }
                if hit { break; }
            }
            m += q;
        }
    }
    b
}

fn eval_many(tab: &Tab, runs: &[u64], cands: &[Vec<(u64, u32)>], threads: usize) -> Vec<u64> {
    let res: Vec<AtomicUsize> = (0..cands.len()).map(|_| AtomicUsize::new(0)).collect(); let next = AtomicUsize::new(0);
    std::thread::scope(|sc| { for _ in 0..threads { sc.spawn(|| loop {
        let i = next.fetch_add(1, Ordering::Relaxed); if i >= cands.len() { break; }
        res[i].store(eval(tab, runs, &cands[i]) as usize, Ordering::Relaxed); }); } });
    res.into_iter().map(|a| a.into_inner() as u64).collect()
}

fn factor(mut n: u64) -> Vec<(u64, u32)> {
    let mut f = vec![]; let mut d = 2u64;
    while d * d <= n { if n % d == 0 { let mut e = 0; while n % d == 0 { n /= d; e += 1; } f.push((d, e)); } d += if d == 2 { 1 } else { 2 }; }
    if n > 1 { f.push((n, 1)); }
    f
}
// primes whose relabelling changes a colour of the run at r
fn movable(r: u64) -> Vec<u64> {
    let mut v = vec![];
    for x in r..r + 3 { for (p, e) in factor(x) { if e % K != 0 && !v.contains(&p) { v.push(p); } } }
    v
}

// Apply relabelling (q -> new label) to the table, labels and run list.
fn apply(tab: &mut Tab, runs: &mut Vec<u64>, lab: &mut HashMap<u64, u32>, mv: &[(u64, u32)]) {
    let s: Vec<(u64, u32)> = mv.iter().map(|&(q, v)| (q, (v + K - lab_of(lab, q)) % K)).collect();
    let top = tab.n + 2;
    for &(q, d) in &s { let mut m = q; while m <= top { let c = tab.ncol(m, &[(q, d)]); tab.set(m, c); m += q; } }
    for &(q, v) in mv { lab.insert(q, v); }
    let mut nr: Vec<u64> = runs.iter().copied().filter(|&r| tab.zrun(r, &[])).collect();
    for &(q, _) in &s { let mut m = q; while m <= top { for st in m.saturating_sub(2).max(1)..=m.min(tab.n) { if tab.zrun(st, &[]) { nr.push(st); } } m += q; } }
    nr.sort_unstable(); nr.dedup(); *runs = nr;
}

fn read_labels(path: &str) -> HashMap<u64, u32> {
    let s = std::fs::read_to_string(path).unwrap(); let mut lab = HashMap::new();
    if path.ends_with(".json") {
        // {"lab": {"2": 0, ...}, "first": ...}
        let body = &s[s.find("\"lab\"").unwrap()..]; let body = &body[body.find('{').unwrap() + 1..body.find('}').unwrap()];
        for kv in body.split(',') { if let Some((k, v)) = kv.split_once(':') {
            lab.insert(k.trim().trim_matches('"').parse().unwrap(), v.trim().parse::<u32>().unwrap() % K); } }
    } else {
        for l in s.lines() { if l.starts_with('#') { continue; } let w: Vec<&str> = l.split_whitespace().collect();
            if w.len() >= 2 { lab.insert(w[0].parse().unwrap(), w[1].parse::<u32>().unwrap() % K); } }
    }
    lab
}
fn write_state(path: &str, lab: &HashMap<u64, u32>, first: u64) {
    let mut v: Vec<(u64, u32)> = lab.iter().map(|(&p, &l)| (p, l)).filter(|&(_, l)| l != 1).collect(); v.sort();
    let body: Vec<String> = v.iter().map(|(p, l)| format!("\"{p}\": {l}")).collect();
    let tmp = format!("{path}.tmp");
    std::fs::write(&tmp, format!("{{\"lab\": {{{}}}, \"first\": {first}, \"tabu\": []}}\n", body.join(", "))).unwrap();
    std::fs::rename(&tmp, path).unwrap();
    let txt = path.trim_end_matches(".json").to_string() + "_labels.txt";
    let mut o = format!("# Erdős #436, k=5, m=3. Labels of primes in Z/5. Every prime NOT listed has label 1.\n# First run of three consecutive zero labels (lsearch): r = {first}\n");
    for (p, l) in &v { o += &format!("{p} {l}\n"); }
    std::fs::write(&txt, o).unwrap();
}

// Change in the number of runs starting below t when the label of q is shifted by d.
// Change in the number of runs starting below t, for each shift d of the label of q (index d), counting only
// multiples m of q in [lo, hi). For q ≥ 3 a window of three contains at most one multiple of q, so one pass serves all d.
fn delta4(tab: &Tab, q: u64, lo: u64, hi: u64, t: u64) -> [i64; 5] {
    let mut res = [0i64; 5];
    if q < 3 {
        for d in 1..K { let s = [(q, d)]; let mut nxt = lo.max(1); let mut m = ((lo + q - 1) / q).max(1) * q;
            while m < hi && m < t + 2 { for st in m.saturating_sub(2).max(nxt)..=m { if st >= t { break; }
                res[d as usize] += tab.zrun(st, &s) as i64 - tab.zrun(st, &[]) as i64; } nxt = m + 1; m += q; } }
        return res;
    }
    let mut m = ((lo + q - 1) / q).max(1) * q;
    while m < hi && m < t + 2 {
        let mut w = 0i64;
        for st in m.saturating_sub(2).max(1)..=m { if st >= t { break; }
            if (st..st + 3).all(|x| x == m || tab.col(x) == 0) { w += 1; } }
        if w > 0 {
            let c = tab.col(m); let mut y = m / q; let mut e = 1u32; while y % q == 0 { y /= q; e += 1; }
            for d in 1..K { res[d as usize] += w * (((c + e * d) % K == 0) as i64 - (c == 0) as i64); }
        }
        m += q;
    }
    res
}

// All relabellings (q, new label) of prime factors q ≥ qmin of the run at r (all factors if none is ≥ qmin),
// with the change in the number of runs starting below t.
fn cand_deltas(tab: &Tab, lab: &HashMap<u64, u32>, rs: &[u64], t: u64, qmin: u64, threads: usize) -> (Vec<(u64, u32)>, Vec<i64>) {
    let mut qs: Vec<u64> = rs.iter().flat_map(|&r| movable(r)).filter(|&q| q >= qmin).collect(); qs.sort(); qs.dedup();
    if qs.is_empty() { qs = rs.iter().flat_map(|&r| movable(r)).collect(); qs.sort(); qs.dedup(); }
    let mut cands: Vec<(u64, u32)> = vec![];
    for &q in &qs { let old = lab_of(lab, q); for v in 0..K { if v != old { cands.push((q, v)); } } }
    // jobs: (prime, slice of [1, t+2)) evaluated in parallel, summed per prime
    let nsl = threads as u64; let jobs: Vec<(usize, u64, u64)> = (0..qs.len()).flat_map(|i| (0..nsl).map(move |j| (i, j * (t + 2) / nsl, (j + 1) * (t + 2) / nsl))).collect();
    let acc: Mutex<Vec<[i64; 5]>> = Mutex::new(vec![[0; 5]; qs.len()]);
    let next = AtomicUsize::new(0); let qsr = &qs;
    std::thread::scope(|sc| { for _ in 0..threads { sc.spawn(|| loop {
        let i = next.fetch_add(1, Ordering::Relaxed); if i >= jobs.len() { break; }
        let (qi, lo, hi) = jobs[i]; let r = delta4(tab, qsr[qi], lo, hi, t);
        let mut a = acc.lock().unwrap(); for d in 0..5 { a[qi][d] += r[d]; } }); } });
    let acc = acc.into_inner().unwrap();
    let ds = cands.iter().map(|&(q, v)| { let qi = qs.iter().position(|&x| x == q).unwrap(); acc[qi][((v + K - lab_of(lab, q)) % K) as usize] }).collect();
    (cands, ds)
}

// Depth-first repair: clear every run starting below t using at most `left` more relabellings. Branches on the
// smallest conflict, trying its `branch` cheapest relabellings (primes not already moved on this path) whose
// resulting conflict count does not exceed the remaining depth. Moves are applied to the table and undone on failure.
struct Rep<'a> { tab: &'a mut Tab, runs: &'a mut Vec<u64>, lab: &'a mut HashMap<u64, u32>, qmin: u64, threads: usize, branch: usize, verbose: usize, nodes: usize, path: Vec<(u64, u32, u32)>, deadline: Instant }
impl<'a> Rep<'a> {
    fn dfs(&mut self, t: u64, left: usize) -> bool {
        let nconf = self.runs.iter().take_while(|&&r| r < t).count();
        if nconf == 0 { return true; }
        if nconf > left || Instant::now() > self.deadline { return false; }
        self.nodes += 1;
        let r = self.runs[0];
        let (cands, ds) = cand_deltas(self.tab, self.lab, &[r], t, self.qmin, self.threads);
        let mut idx: Vec<usize> = (0..cands.len()).filter(|&i| !self.path.iter().any(|x| x.0 == cands[i].0) && nconf as i64 + ds[i] <= left as i64 - 1).collect();
        idx.sort_by_key(|&i| ds[i]); idx.truncate(self.branch);
        if self.path.len() < self.verbose { let mut all: Vec<usize> = (0..cands.len()).collect(); all.sort_by_key(|&i| ds[i]);
            eprintln!("{}r={r} nconf={nconf} left={left} best moves {:?}", "  ".repeat(self.path.len()), all.iter().take(8).map(|&i| (cands[i].0, cands[i].1, ds[i])).collect::<Vec<_>>()); }
        for i in idx {
            let (q, v) = cands[i]; let old = lab_of(self.lab, q);
            apply(self.tab, self.runs, self.lab, &[(q, v)]); self.path.push((q, old, v));
            if self.dfs(t, left - 1) { return true; }
            self.path.pop(); apply(self.tab, self.runs, self.lab, &[(q, old)]);
        }
        false
    }
}

fn repair(tab: &mut Tab, runs: &mut Vec<u64>, lab: &mut HashMap<u64, u32>, a: &HashMap<String, String>, out: &str,
          threads: usize, budget: f64, log: &mut dyn FnMut(String)) {
    let g = |k: &str, d: f64| a.get(k).map(|v| v.parse::<f64>().unwrap()).unwrap_or(d);
    let qmin = g("qmin", 30.0) as u64; let dmax = g("dmax", 12.0) as usize; let branch = g("branch", 3.0) as usize;
    let wall_time = g("walltime", 1800.0);
    let t0 = Instant::now();
    let mut best = runs[0]; write_state(out, lab, best);
    log(format!("repair: start first run {best}, qmin={qmin} dmax={dmax} branch={branch} walltime={wall_time}"));
    while t0.elapsed().as_secs_f64() < budget && best + 3 <= tab.n {
        let t = best + 1; let tw = Instant::now();
        let deadline = tw + std::time::Duration::from_secs_f64(wall_time.min(budget - t0.elapsed().as_secs_f64()).max(1.0));
        let mut rep = Rep { tab: &mut *tab, runs: &mut *runs, lab: &mut *lab, qmin, threads, branch, verbose: g("verbose", 0.0) as usize, nodes: 0, path: vec![], deadline };
        let mut ok = false; let mut dused = 0;
        for d in 1..=dmax { dused = d; if rep.dfs(t, d) { ok = true; break; } if Instant::now() > deadline { break; } }
        let (nodes, path) = (rep.nodes, rep.path.clone());
        if !ok { log(format!("stuck at {best}: no repair within depth {dused} ({nodes} nodes, {:.0}s)", tw.elapsed().as_secs_f64())); break; }
        let nb = runs.first().copied().unwrap_or(tab.n + 1);
        let mv: Vec<String> = path.iter().map(|&(q, o, v)| format!("{q}:{o}->{v}")).collect();
        log(format!("NEW BEST {nb} (+{}) depth {} [{}] nodes {nodes} {:.1}s", nb - best, path.len(), mv.join(" "), tw.elapsed().as_secs_f64()));
        best = nb; write_state(out, lab, best);
    }
    log(format!("repair end: best {best}; best state in {out}"));
}

// Min-conflicts walk (WalkSAT style). Conflicts = runs starting at or below the best first run found so far.
// Each step picks a conflict, tries every relabelling of each prime factor q ≥ qmin of its three numbers, and applies
// the one with the smallest change in the number of conflicts (random choice with probability `noise`; recently moved
// primes are tabu unless the move clears all conflicts). Zero conflicts ⇒ the first run moved past the best: record it.
// After `restart` steps without a new best, the walk returns to the best labelling (by undoing its moves).
fn walk(tab: &mut Tab, runs: &mut Vec<u64>, lab: &mut HashMap<u64, u32>, a: &HashMap<String, String>, out: &str,
        threads: usize, budget: f64, log: &mut dyn FnMut(String)) {
    let g = |k: &str, d: f64| a.get(k).map(|v| v.parse::<f64>().unwrap()).unwrap_or(d);
    let qmin = g("qmin", 30.0) as u64; let noise = g("noise", 0.1); let tenure = g("tenure", 10.0) as usize;
    let restart = g("restart", 400.0) as usize; let cap = g("cap", 6.0) as i64; let maxconf = g("maxconf", 40.0) as usize; let slack = g("slack", 2.0) as i64; let large = g("large", 0.0) == 1.0; let greedy = g("greedy", 0.0) == 1.0; let mut rng = g("seed", 12345.0) as u64 | 1;
    let mut rnd = move || { rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17; rng };
    let t0 = Instant::now();
    let mut best = runs[0]; write_state(out, lab, best);
    let mut undo: Vec<(u64, u32)> = vec![]; // (prime, label before the move) since the best labelling
    let mut tabu: HashMap<u64, usize> = HashMap::new();
    let (mut step, mut since, mut nbest) = (0usize, 0usize, 0usize);
    log(format!("walk: start first run {best}, qmin={qmin} noise={noise} tenure={tenure} restart={restart} cap={cap} maxconf={maxconf}"));
    while t0.elapsed().as_secs_f64() < budget {
        let t = best + 1;
        let nconf = runs.iter().take_while(|&&r| r < t).count();
        if nconf == 0 {
            best = runs.first().copied().unwrap_or(tab.n + 1); nbest += 1;
            write_state(out, lab, best);
            log(format!("NEW BEST {best} (step {step}, {} moves since previous best)", undo.len()));
            undo.clear(); since = 0;
            if best + 3 > tab.n { log(format!("best beyond table N={}: stop", tab.n)); break; }
            continue;
        }
        step += 1; since += 1;
        if since > restart || nconf > maxconf {
            for &(q, v) in undo.iter().rev() { apply(tab, runs, lab, &[(q, v)]); }
            assert_eq!(runs.first().copied(), Some(best), "undo did not restore the best labelling");
            log(format!("restart at step {step}: undid {} moves, back to {best}", undo.len()));
            undo.clear(); since = 0; tabu.clear(); continue;
        }
        let conf: Vec<u64> = runs.iter().copied().take_while(|&r| r < t).collect();
        let r = conf[(rnd() % conf.len() as u64) as usize];
        let (cands, ds) = if greedy { cand_deltas(tab, lab, &conf, t, qmin, threads) } else { cand_deltas(tab, lab, &[r], t, qmin, threads) };
        let ok: Vec<usize> = (0..cands.len()).filter(|&i| ds[i] <= cap && (tabu.get(&cands[i].0).map_or(true, |&u| u < step) || nconf as i64 + ds[i] == 0)).collect();
        let pool: Vec<usize> = if ok.is_empty() { (0..cands.len()).filter(|&i| ds[i] <= cap).collect() } else { ok };
        let pool: Vec<usize> = if pool.is_empty() && undo.is_empty() { (0..cands.len()).collect() } else { pool };
        if pool.is_empty() { since = restart + 1; continue; }
        let mn0 = pool.iter().map(|&i| ds[i]).min().unwrap();
        let near: Vec<usize> = pool.iter().copied().filter(|&i| ds[i] <= mn0.max(0) + slack).collect();
        let pick = if (rnd() % 10000) as f64 / 10000.0 < noise { near[(rnd() % near.len() as u64) as usize] } else {
            let mn = pool.iter().map(|&i| ds[i]).min().unwrap(); let bestc: Vec<usize> = pool.iter().copied().filter(|&i| ds[i] == mn).collect();
            if large { *bestc.iter().max_by_key(|&&i| cands[i].0).unwrap() } else { bestc[(rnd() % bestc.len() as u64) as usize] } };
        let (q, v) = cands[pick]; let old = lab_of(lab, q);
        apply(tab, runs, lab, &[(q, v)]); undo.push((q, old)); tabu.insert(q, step + tenure);
        let nc2 = runs.iter().take_while(|&&r| r < t).count();
        assert_eq!(nc2 as i64, nconf as i64 + ds[pick], "delta evaluation disagrees with applied table");
        if step % 25 == 0 { log(format!("step {step}: conflicts {nc2} (move {q}:{old}->{v}, d={}), best {best}, bests {nbest}", ds[pick])); }
    }
    log(format!("walk end: best {best}, steps {step}, new bests {nbest}; best state in {out}"));
}

fn main() {
    let mut a = HashMap::new();
    for s in std::env::args().skip(1) { if let Some((k, v)) = s.split_once('=') { a.insert(k.to_string(), v.to_string()); } }
    let g = |k: &str, d: f64| a.get(k).map(|v| v.parse::<f64>().unwrap()).unwrap_or(d) as u64;
    let nmax = g("N", 8e9); let threads = g("threads", 7.0) as usize; let mut depth = g("depth", 3.0) as usize; let mut beam = g("beam", 64.0) as usize;
    let dmax = g("dmax", 5.0) as usize; let wmax = g("wmax", 4096.0) as usize; let budget = g("budget", 21600.0) as f64;
    let maxc = g("maxc", 200000.0) as usize; // cap on candidates evaluated per level
    let out = a.get("out").cloned().unwrap_or("runs/lsearch_state.json".into());
    let logp = a.get("log").cloned().unwrap_or("runs/lsearch.log".into());
    let src = a.get("labels").or(a.get("in")).cloned().unwrap_or("runs/greedy_state.json".into());
    let t0 = Instant::now();
    let mut lab = read_labels(&src);
    let mut logf = std::fs::OpenOptions::new().create(true).append(true).open(&logp).unwrap();
    macro_rules! log { ($($t:tt)*) => {{ let s = format!("[{:>7.0}s] {}", t0.elapsed().as_secs_f64(), format!($($t)*)); println!("{s}"); writeln!(logf, "{s}").unwrap(); }} }
    log!("start: labels={src} ({} entries) N={nmax} threads={threads}", lab.len());
    let mut tab = build(&lab, nmax, threads);
    let mut runs = all_runs(&tab, threads);
    log!("table built: {} runs <= N, first = {:?}", runs.len(), runs.first());
    if g("check", 0.0) == 1 { println!("first run at r={}", runs.first().copied().unwrap_or(0)); return; }
    // optional validation of the incremental evaluator: moves=p:v,p:v,... evaluated incrementally, then applied
    if let Some(ms) = a.get("moves") {
        let mv: Vec<(u64, u32)> = ms.split(',').map(|x| { let (p, v) = x.split_once(':').unwrap(); (p.parse().unwrap(), v.parse().unwrap()) }).collect();
        let s: Vec<(u64, u32)> = mv.iter().map(|&(q, v)| (q, (v + K - lab_of(&lab, q)) % K)).collect();
        let e = eval(&tab, &runs, &s); apply(&mut tab, &mut runs, &mut lab, &mv);
        println!("moves {ms}: eval first run r={e}, after apply r={:?}", runs.first()); return;
    }
    if a.get("mode").map(|s| s.as_str()) == Some("diag") {
        // Δ(#runs below the first run + 1) for every relabelling of a prime factor of the first run
        let r = runs[0]; let t = r + 1;
        for q in movable(r) { let d4 = delta4(&tab, q, 0, t + 2, t); let old = lab_of(&lab, q);
            println!("q={q} lab={old} delta by new label: {:?}", (0..K).filter(|&v| v != old).map(|v| (v, d4[((v + K - old) % K) as usize])).collect::<Vec<_>>()); }
        return;
    }
    if a.get("mode").map(|s| s.as_str()) == Some("repair") {
        repair(&mut tab, &mut runs, &mut lab, &a, &out, threads, budget, &mut |s: String| log!("{}", s));
        return;
    }
    if a.get("mode").map(|s| s.as_str()) == Some("walk") {
        walk(&mut tab, &mut runs, &mut lab, &a, &out, threads, budget, &mut |s: String| log!("{}", s));
        return;
    }
    let mut cur = runs[0]; let start = cur; write_state(&out, &lab, cur);
    let mut best = cur; let mut nacc = 0usize; let mut nkick = 0usize; let mut rng = g("seed", 12345.0) | 1;
    let (depth0, beam0) = (depth, beam);
    while t0.elapsed().as_secs_f64() < budget {
        // beam search: nodes are move sets (q, new label), scored by their first run
        let mut frontier: Vec<(Vec<(u64, u32)>, u64)> = vec![(vec![], cur)];
        let mut seen: HashSet<Vec<(u64, u32)>> = HashSet::new();
        let mut acc: Option<(Vec<(u64, u32)>, u64, usize)> = None; let mut neval = 0usize; let mut trunc = false;
        for d in 1..=depth {
            let mut cands: Vec<Vec<(u64, u32)>> = vec![];
            'f: for (s, f) in &frontier {
                if *f > tab.n { continue; }
                for q in movable(*f) {
                    if s.iter().any(|&(p, _)| p == q) { continue; }
                    let old = lab_of(&lab, q);
                    for v in 0..K { if v == old { continue; }
                        let mut c = s.clone(); c.push((q, v)); c.sort();
                        if seen.insert(c.clone()) { cands.push(c); if cands.len() >= maxc { trunc = true; break 'f; } } }
                }
            }
            if cands.is_empty() { break; }
            let ds: Vec<Vec<(u64, u32)>> = cands.iter().map(|c| c.iter().map(|&(q, v)| (q, (v + K - lab_of(&lab, q)) % K)).collect()).collect();
            let fs = eval_many(&tab, &runs, &ds, threads); neval += fs.len();
            let mut idx: Vec<usize> = (0..cands.len()).collect(); idx.sort_by_key(|&i| std::cmp::Reverse(fs[i]));
            if fs[idx[0]] > cur { acc = Some((cands[idx[0]].clone(), fs[idx[0]], d)); break; }
            if idx.len() > beam { trunc = true; }
            frontier = idx.iter().take(beam).map(|&i| (cands[i].clone(), fs[i])).collect();
        }
        match acc {
            Some((mv, f, d)) => {
                let olds: Vec<String> = mv.iter().map(|&(q, v)| format!("{q}:{}->{v}", lab_of(&lab, q))).collect();
                apply(&mut tab, &mut runs, &mut lab, &mv);
                let nf = runs.first().copied().unwrap_or(tab.n + 1);
                assert_eq!(nf, f, "incremental evaluation disagrees with applied table");
                nacc += 1;
                log!("accept #{nacc} depth {d} [{}]: {cur} -> {f} (+{}) evals={neval} runs<=N={}", olds.join(" "), f - cur, runs.len());
                cur = f;
                if cur > best { best = cur; write_state(&out, &lab, cur); log!("NEW BEST {best}"); }
                if cur > tab.n { log!("first run beyond table N={}: stop (rebuild with larger N)", tab.n); break; }
                depth = depth0; beam = beam0;
            }
            None => {
                log!("stuck at {cur} with depth={depth} beam={beam} trunc={trunc} (evals={neval})");
                if !trunc && depth < dmax { depth += 1; }
                else if beam < wmax { beam *= 4; }
                else if depth < dmax { depth += 1; beam = beam0; }
                else {
                    // plateau kick: apply a random move set among the best non-improving ones of the deepest level
                    rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17;
                    let top = frontier.len().min(32); if top == 0 { log!("nothing to kick"); break; }
                    let (mv, f) = frontier[(rng % top as u64) as usize].clone();
                    let olds: Vec<String> = mv.iter().map(|&(q, v)| format!("{q}:{}->{v}", lab_of(&lab, q))).collect();
                    apply(&mut tab, &mut runs, &mut lab, &mv);
                    assert_eq!(runs.first().copied().unwrap_or(tab.n + 1), f);
                    nkick += 1; log!("kick #{nkick} [{}]: {cur} -> {f} (best {best})", olds.join(" "));
                    cur = f; depth = depth0; beam = beam0;
                }
            }
        }
    }
    log!("end: start {start} -> best {best} (current {cur}); accepted {nacc}, kicks {nkick}; best state in {out}");
}
