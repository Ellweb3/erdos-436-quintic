# Erdős Problem #436: three consecutive quintic residues

[Erdős Problem #436](https://www.erdosproblems.com/436) concerns r(k,m,p), the least r such that r, r+1, …, r+m−1 are all k-th power residues mod p. Let Λ(k,m) = limsup over primes p of r(k,m,p).

What is already known:
- Λ(3,3) = 23532 (Lehmer, Lehmer, Mills, Selfridge 1962).
- Λ(k,3) = ∞ for even k.
- Λ(k,m) = ∞ for m ≥ 4 (Graham).
- Λ(k,2) < ∞ (Hildebrand).

**Open:** is Λ(k,3) finite for odd k ≥ 5? The first case is k = 5.

This repository contains:

1. A new lower bound **Λ(5,3) ≥ 2 743 420 220**, with a certificate and an independent verifier.
2. A Lean 4 / Mathlib proof that character-type labelings can never show Λ(k,3) = ∞ for odd k.
3. A note on the dynamical (Furstenberg-system) reformulation of the remaining gap, plus numerical evidence on which labelings delay runs.

Nothing here settles finiteness. Status: research notes, not peer-reviewed.

## 1. Reduction

Give every prime q a label a_q ∈ Z/k. Extend the labels completely additively: f(n) = Σ v_q(n)·a_q mod k.

By Kummer theory and Chebotarev, every finite assignment of labels is realised by the k-th power character of infinitely many primes p (Mills 1963). So any labeling whose first run of three consecutive zeros starts at r gives Λ(k,3) ≥ r.

By König's lemma, Λ(k,3) < ∞ if and only if every completely additive f : ℕ → Z/k has three consecutive zeros.

## 2. Lower bound Λ(5,3) ≥ 2 743 420 220

The labeling is in `verify/labels_record.txt`:
- 39 listed primes, mostly label 0, a few label 2;
- every prime not listed has label 1.

The first n with f(n) = f(n+1) = f(n+2) = 0 is n = 2 743 420 220.

The previous best value I found online was 37 329 226 ([erdosproblemaday report](https://erdosproblemaday.com/report/436), unrefereed). In his 1966 Bulletin AMS address *Mechanized mathematics* (p. 748), D. H. Lehmer posed the existence of such a constant C for p > 3331. He wrote that it must exceed 76 613 and that he expected it to be below a million.

The search went in stages:
- exhaustive labelings of the primes ≤ 23 (`labsearch`): base labeling with zeros on {2,5,7,11,13,17,23}, first run at 1 093 540 437;
- first-improvement greedy relabelling of prime factors of the run members (`scripts/greedy.py`), until no single change helps.

Verify independently (plain C, single thread, about 1 minute):

```sh
cc -O3 -o verify/verify verify/verify.c -lm
./verify/verify verify/labels_record.txt 2743420220   # OK: first run ... r = 2743420220
./verify/verify verify/labels_base.txt   1093540437
```

## 3. Rust tools (`cargo build --release`)

| binary | purpose |
|---|---|
| `csp` | Lehmer–Lehmer–Mills–Selfridge method as a constraint search over S-smooth windows. Reproduces Λ(3,3)=23532, Λ(4,2)=1224, Λ(5,2)=7888; UNSAT side of Λ(6,2)=202124. For k=5, m=3 it stays SAT up to P=3000, N=10⁷. |
| `firsttrip` | Segmented sieve: first run for an explicit labeling (`zero=`, `lab=p:v,...`, `modlab=M:l0,...`, `def=`), with densities via `count=1`. |
| `labsearch` | Exhaustive labelings of the primes ≤ B. |
| `smooth`, `push`, `main` | Earlier experiments. |

## 4. Characters cannot do it (Lean)

`lean/Erdos436.lean` (`lake exe cache get && lake build`; no `sorry`; axioms `propext, Classical.choice, Quot.sound`).

**Theorem `run_of_character_labeling`.** Assume:
- k is odd and Q ≥ 2;
- f is completely additive;
- f agrees at every prime p ∤ Q with a homomorphism ψ : (Z/Q)ˣ → Z/k.

Then f(Q^k − 1) = f(Q^k) = f(Q^k + 1) = 0.

Proof: Q^k ± 1 ≡ ±1 mod Q, and ψ(−1) = 0 because k is odd. Also f(Q^k) = k·f(Q) = 0.

So periodic (Dirichlet-character) constructions can prove Λ(k,4) = ∞ and Λ(k,3) = ∞ for even k, but never Λ(k,3) = ∞ for odd k. A counterexample, if one exists, must be aperiodic.

### 4b. The pretentious case

`lean/Erdos436/Pretentious.lean` proves `run_of_character_labeling_off_finite` (no `sorry`, standard axioms). Suppose f agrees with ψ at all primes outside a **finite** exceptional set B and the primes dividing Q, where the labels on B are arbitrary. Then f has three consecutive zeros, at n = N^k − 1 with N = 2·Q·∏_{p∈B} p.

`docs/pretentious.md` gives a paper proof of the infinite version, which is not formalized. If Σ_{p∈B} 1/p < ∞, then runs have positive lower density. The proof sieves the triples (6Q)^k·t − 1, (6Q)^k·t, (6Q)^k·t + 1, and it was checked numerically on random labelings.

For μ_k-valued g, "g pretends to be a Dirichlet character χ" means exactly that Σ_{g(p)≠χ(p)} 1/p < ∞. So this settles every labeling that pretends to be a character. Twists n^{it} are not treated.

## 5. Where the difficulty is

- **Correlations.** The remaining case needs three-point correlations g^{j₁}(n)g^{j₂}(n+1)g^{j₃}(n+2) with j₁+j₂+j₃ ≡ 0 mod k, where g = e(f/k). Tao's and Tao–Teräväinen's results do not cover these: value-pattern results need total density ≥ 1, and here it is 3/k.
- **Dynamics.** By Frantzikinakis–Host (arXiv 1804.08556), the Furstenberg systems of g are factors of systems whose ergodic components are nil × Bernoulli. That is structure up to isomorphism, which says nothing about the cylinder [1,1,1].
- **A conditional statement** (`docs/conditional.md`, proof written out and independently reviewed internally; not refereed). Combine Frantzikinakis–Lemańczyk–de la Rue (arXiv 2304.03121, Thm 2.4: trivial rational spectrum ⇔ strong stationarity) with Furstenberg multiple recurrence. If some logarithmic Furstenberg system of g has trivial rational spectrum, then runs of three (indeed of any length) consecutive zeros have positive upper log density. This holds for every k ≥ 2.
- **Where the gap now sits.** The open case is the "hidden rotation" one: aperiodic g whose Furstenberg systems have rational spectrum. That question is open even for the Liouville function.

## 6. Numerical observation: synchronisation delays runs

Large primes were split into classes by p mod M, with one label per class (`scripts/dimsearch.py`, logs in `runs/`). Over all 520 class labelings tried for M ∈ {3,4,5,8,12}:
- giving every class the same label always does best (1 093 540 437);
- every non-synchronised choice has its first run below 160 000.

Heuristically, a labeling avoiding runs for long must be "one-dimensional": almost all primes, weighted by 1/p, carry the same label, so f(n) ≈ Ω'(n) mod k. Runs are then delayed only by the slow (log log n) equidistribution of Ω mod k. Proving such a rigidity statement is a possible route; we do not have it.

## Layout

```
src/            Rust search tools
verify/         independent C verifier + certificate labelings
lean/           Lean 4 proofs: character lemma, finite-exception pretentious case
docs/           paper proof of the pretentious case (Σ 1/p < ∞)
scripts/        greedy improvement and class-labeling search
runs/           logs of the record search and the class-labeling experiment
```

Developed with Claude Code (Anthropic).
