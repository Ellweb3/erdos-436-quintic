//! Port of scripts/admissible_3k4/maxadm_big.c (same CLI and output): max admissible |A| in Z/p,
//! T = {+-1,+-2}. Uses the bitset branch and bound of maxadm (incremental candidate filter,
//! validated against the C direct-test version), parallel over the two top levels; p <= 1024.
//!   maxadm_big p [mode]   (extension: mode 1 = T={1,2}; the output line then ends in "mode=1")
use erdos436_search::{dispatch_w, Adm, NoAcc};

fn run<const W: usize>(adm: &Adm) -> usize {
    adm.search::<W, NoAcc>(0, &NoAcc).0
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let p: usize = args[1].parse().unwrap();
    let mode: i32 = if args.len() > 2 { args[2].parse().unwrap() } else { 0 };
    let adm = Adm::new(p, mode);
    let best = dispatch_w!(p, run(&adm));
    let f = (p + 3) / 6;
    println!(
        "p={} max|A|={} floor((p+3)/6)={} {}{}",
        p,
        best,
        f,
        if best == f { "" } else { "  <-- DIFFERS" },
        if mode != 0 { "  mode=1 (T={1,2})" } else { "" }
    );
}
