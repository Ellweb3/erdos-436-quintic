# Three consecutive quintic residues: Erdős Problem #436

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.25016750.svg)](https://doi.org/10.5281/zenodo.25016750) [![ci](https://github.com/Ellweb3/erdos-436-quintic/actions/workflows/ci.yml/badge.svg)](https://github.com/Ellweb3/erdos-436-quintic/actions)

> Is there a constant C such that every large prime p has three consecutive 5th-power residues below C?

> **Update (v1.7, 17 December 2026).** Yes: **Yair Lavi proved Λ(5,3) < ∞** ([preprint, doi:10.5281/zenodo.25309371](https://doi.org/10.5281/zenodo.25309371)), building on the pretentious case below, the Tao–Teräväinen structure theorem and a research note in C. Davis's collection. His proof gives no explicit constant, so **3 669 607 237 ≤ Λ(5,3) < ∞** and the value is open; Λ(k,3) for odd k ≥ 7 is also open. We read the paper in full (AI-assisted, three independent passes) and found no errors: [`docs/lavi_review.md`](docs/lavi_review.md). The rest of this README is as of v1.6.

This repository holds a new lower bound for Λ(5,3), proofs (on paper and in Lean 4) that every labelling which pretends to be a character has the required runs, and a reduction showing where the problem is still open. The preprint is in [`paper/`](paper/erdos436.tex).

| | Result | Status |
|---|---|---|
| 1 | **Λ(5,3) ≥ 3 669 607 237** | certificate checked by three separate programs (Rust, C, and an independent C sieve) |
| 2 | Labellings equal to a Dirichlet character have a run, at Q^k − 1 | Lean 4 ✔ |
| 3 | The same holds for characters with finitely many exceptional primes | Lean 4 ✔ |
| 4 | The same holds with exceptions on any set where Σ 1/p < ∞ (existence; positive density) | Lean 4 ✔ for existence, paper for positive density |
| 5 | A Furstenberg system with trivial rational spectrum gives runs of positive density | paper, refereed internally |
| 6 | Constraints a counterexample must satisfy, with a local law that has no runs | conditional / heuristic, labelled as such |
| 7 | Barrier: for k ≥ 6 colours a process satisfying all the model axioms has no runs (`docs/dp_axiom.md`) | paper, Prop. 12, refereed internally |
| 8 | Under the model axioms, runs are decided by the Kronecker factor; a large class of models beyond LD families reduces to the two-twist problem B₂ (`docs/non_ld.md`) | paper, §6, refereed internally |
| — | Is Λ(5,3) finite? | **yes**, proved by Y. Lavi (Dec 2026), not here; value open |

## The problem in one paragraph

For a prime p, let r(k,m,p) be the first r such that r, r+1, …, r+m−1 are all k-th power residues mod p, and let Λ(k,m) = limsup_p r(k,m,p). The following were known:
- Λ(3,3) = 23 532 (Lehmer, Lehmer, Mills and Selfridge, 1962);
- Λ(k,2) < ∞ (Hildebrand);
- Λ(k,m) = ∞ for m ≥ 4 (Graham);
- Λ(k,3) = ∞ for even k.

For odd k ≥ 5 the question is **open**. In 1966 D. H. Lehmer guessed that the constant for k = 5 is below 10⁶; result 1 shows it is more than 2700 times larger.

Restated, the question becomes a game.
- Give every prime a label in ℤ/5. A number's label is the sum of the labels of its prime factors, counted with multiplicity.
- Can the labels be chosen so that three consecutive numbers **never** all have label 0?
- By Kummer–Chebotarev (Mills 1963), any finite choice of labels is realised by infinitely many primes p. By König's lemma, Λ(5,3) < ∞ exactly when no labelling of all primes avoids runs.

## Quick start

```sh
make verify      # C verifier: both certificates (~1 min, no dependencies)
make reproduce   # Rust: reproduces Λ(3,3)=23532, Λ(5,2)=7888, Λ(4,2)=1224
make rust-search # Rust exact searches of docs/ (search/), checked bit-for-bit against C references
make lean        # Lean 4 + Mathlib: builds and checks the proofs
make paper       # LaTeX → PDF (tectonic or latexmk)
```

Expected output of `make verify`:

```
OK: first run of three consecutive zero labels starts at r = 1093540437
OK: first run of three consecutive zero labels starts at r = 2770035192
OK: first run of three consecutive zero labels starts at r = 3669607237
```

## The certificate

The certificate is [`verify/labels_record.txt`](verify/labels_record.txt). It lists 239 primes (90 with label 0, 124 with label 2, 18 with label 3, 7 with label 4); every prime not listed has label 1. The previous record certificate (first run at 2 770 035 192, 38 primes) is kept as [`verify/labels_record_2770035192.txt`](verify/labels_record_2770035192.txt).

It was found in four stages:
1. Exhaustive search over the labels of primes ≤ 23 (`labsearch`). The best labelling puts zeros on {2,5,7,11,13,17,23} and has its first run at 1 093 540 437.
2. Greedy local search (`scripts/greedy.py`), which relabels prime factors of the current first run, up to 2 743 420 220.
3. A depth-2 search (`scripts/lookahead.py`), which changes two labels at once: 2 770 035 192, then 2 831 989 841.
4. An in-process Rust local search (`src/bin/lsearch.rs`): a table of all labels up to 8·10⁹ with incremental evaluation (relabelling q only touches multiples of q), beam search and then a min-conflicts walk, up to 3 669 607 237. It stops there because all three members of the first run have only small prime factors.

The previous best value found online was 37 329 226.

## Lean 4

Everything is in [`lean/`](lean/): Lean `v4.35.0-rc2` and Mathlib `v4.35.0-rc2`. There are no `sorry`s, and only the axioms `propext`, `Classical.choice` and `Quot.sound` are used.

| Theorem | File |
|---|---|
| `run_of_character_labeling` | `Erdos436.lean` |
| `run_of_character_labeling_off_finite` | `Erdos436/Pretentious.lean` |
| `run_of_character_labeling_off_summable` | `Erdos436/Sieve.lean` |

The summable case avoids the prime number theorem: it uses the convergent tail of Σ 1/p twice.

## Where the problem is still open

[`docs/`](docs/) holds the detailed notes:
- `pretentious.md`: the sieve proof;
- `conditional.md`: trivial rational spectrum implies runs;
- `reduction.md` and `padic.md`: what a counterexample must look like;
- `bohr_obstruction.md`: why rotation-type obstructions fail;
- `kneser.md`: Kneser-type statements and their limits;
- `dp_axiom.md`: the per-prime dilation axiom, twisted-Bohr models, and the k ≥ 6 barrier.

A counterexample g would have to:
- pretend to no character;
- have a hidden **p-adic** rotation in every logarithmic Furstenberg system;
- under standard hypotheses, have uniform pairs at every distance and a density of monochromatic 3-term progressions c(r) that vanishes at r = 1 but not identically.

Settling whether this can happen is the core of the problem. It is closely related to open cases of the Chowla–Elliott conjectures. Even the "synchronised" labelling f(n) = Ω(n) mod 5 is open; our record labellings are this labelling corrected at finitely many primes.

## Repository layout

```
paper/        preprint (LaTeX)
verify/       two independent C verifiers + certificates
src/          Rust tools: csp (LLMS method as constraint search), firsttrip (segmented sieve),
              labsearch (exhaustive small-prime labels), smooth, push
search/       Rust (rayon) exact searches for the notes in docs/: cells, cells2d, alpha, maxadm,
              maxadm_big, wcover, enum_near, enum_max, zp_check
scripts/      greedy / lookahead record search, experiments; *.c = C reference versions of search/
lean/         Lean 4 proofs
docs/         research notes
explainer/    interactive explainer and puzzle game (open the .html files in a browser)
runs/         logs of the searches
```

## Credits

The computations, proof drafts and formalisation were done with the help of Claude (Anthropic). All Lean statements are machine-checked. The paper proofs were checked by separate AI review passes, but have not yet been refereed by an external human referee.

Code: MIT licence.
