# Admissible sets without the 3k−4 conjecture: union bounds, run structure, covering

> **Review status (independent referee, 2026-12-09).** Mathematically sound, with one MAJOR scope correction:
> everything here works with the **four** twists {±1, ±2} (Problem B / LD(3,1)). It does **not** bound the two-twist
> supremum μ* of `freiman_circle.md` Thm 4.2, and does **not** apply to Problem B₂ of `ld_families.md`
> (with two twists |2·A + {1,2}| = 2k exactly and Prop 3 fails). Read every "push μ* below 0.2386" below as
> "bound the four-twist supremum σ₁". Numerically nothing is lost: with T = {1, 2} the referee re-ran `maxadm`
> and got the same maximum ⌊(p+3)/6⌋ for all primes 11 ≤ p ≤ 61.
> Further corrections: the "ideas 1–3 cannot pass 1/4" statement is a restricted no-go (it excludes bounds that must
> hold for all k ≤ (p+3)/6, not density-dependent bounds near k ≈ p/5); run structure gives m ≤ (k+1)/2 at k ≥ p/5;
> Lemma 5 gets t ≥ ρk − 2 (not ρk − 1); Cor 4 needs C ≥ 0 and is close to a restatement of the target;
> the identity |2·A+T| = 4|A| − 2|A∩(A+v)| needs p ≥ 11. The "p ≤ 31 at every k" minimum is not in any log.
> Paper use: only the numerical line "max four-twist admissible set in ℤ/p is ⌊(p+3)/6⌋ for 11 ≤ p ≤ 157".


Scope: try to push m(E) ≤ μ* = 0.238572 (Thm 4.2 of `freiman_circle.md`) below 0.2386, ideally below 1/5, **without** the ℤ/p 3k−4 conjecture, using only admissibility. Scripts are in `scripts/admissible_3k4/`.

Labels:
- **PROVED**: complete proof here, or a cited lemma of this repo.
- **NUMERICAL**: exact computer search, cross-checked as described.
- **HEURISTIC**, **FALSE**: as stated.

This note has **not been refereed**.

**Outcome: no unconditional improvement of μ* = 0.2386 was obtained.** Four things are recorded instead:
- a clean ℤ/p reformulation and transfer;
- a proof that ideas 1–3 of the brief (union bounds plus Cauchy–Davenport/Kneser) cannot go below 1/4 in ℤ/p;
- a new unconditional structural fact (run structure, Prop. 3), which turns the problem into a question about a few intervals at twist ≈ p/3;
- numerics up to p = 157, which locate the mechanism that does work in small cases (a covering of a neighbourhood of 0, Lemma 3.1 type).

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | Exact ℤ/p model: A ⊂ ℤ/p with (A+A) ∩ (2·A + T) = ∅, T = {±1, ±2} (δ = 1 WLOG). If α(p) := max\|A\| ≤ cp + o(p) along primes, then every admissible E ⊂ 𝕋 has m(E) ≤ c | **PROVED** (Prop. 1) |
| 2 | Exact identity \|2·A + T\| = 4\|A\| − 2\|A ∩ (A+v)\|, with v = 3·2⁻¹. Hence \|A+A\| + 4\|A\| − 2\|A ∩ (A+v)\| ≤ p | **PROVED** (Prop. 2) |
| 3 | Union bounds (ideas 1–3) cannot beat 1/4 in ℤ/p: the admissible family A = u·[0,k) with 2u = 3 and 6k ≤ p+3 has \|A+A\| + \|2·A+T\| = 4k+1 ≈ 2p/3 | **PROVED** (Prop. 2′) |
| 4 | **Run structure.** Every admissible A with \|A\| = k is a union of m ≤ (p+1−4k)/2 APs of common difference v. After dilating by v⁻¹, A is a union of m intervals and the twist becomes δ* with 3δ* ≡ 2, i.e. ‖δ*‖ = (p±2)/3. At k ≥ p/5: m ≤ k/2. At k ≥ μ*p: m ≤ 0.096k | **PROVED** (Prop. 3) |
| 5 | Conditional: if a union of m intervals admissible at such a δ* has k ≤ p/6 + Cm + O(1), then σ ≤ (1+3C)/(6(1+2C)). This is < μ* for C < 3.14 and < 1/5 for C < 1/3 | **PROVED** (Cor. 4); the hypothesis is open |
| 6 | Covering target: if W := A+A−2·A ⊇ q·[−t, t] with t ≥ ρk − 1, then k ≤ p/(3ρ). Here ρ > 1.398 beats μ*, ρ > 5/3 gives 1/5, and ρ = 2 is Lemma 3.1 | **PROVED** (Lemma 5) |
| 7 | α(p) = ⌊(p+3)/6⌋ for every prime 11 ≤ p ≤ 157 | **NUMERICAL** (exact B&B, cross-checked against brute force for p ≤ 31) |
| 8 | Every admissible A with \|A\| ≥ ≈0.115p (p ∈ {31, 43, 61, 79, 89}) has W ⊇ q·[−(2k−2), 2k−2] for some q, i.e. ρ = 2 | **NUMERICAL** |
| 9 | All admissible A with \|A\| ≥ α(p)−2 (p = 61, 67, 71) have r = \|2A\|−2k ∈ [−1, 4] and lie in an AP of length ≤ k+r+1 | **NUMERICAL** |

## 1. The exact ℤ/p model

**Prop. 1 (PROVED).**
1. **Setup.** Let p ≥ 11 be prime and δ ≢ 0. Admissibility at δ (no x, y, w ∈ A with x + w − 2y ∈ {±δ, ±2δ}) is invariant under x ↦ δ⁻¹x. So WLOG δ = 1 and T = {±1, ±2}.
2. **Sumset form.** Admissibility says exactly (A+A) ∩ (2·A + T) = ∅, where 2·A = {2a}.
3. **Transfer.** Lemma 4.1 of `freiman_circle.md` turns an admissible E with m(E) = μ into J ⊂ ℤ/p with |J| ≥ (μ−ε)p that avoids a + c − 2b ∈ {δ, 2δ}. The same proof, through Theorem B of `problem_b.md` with all four twists, also gives −δ, −2δ. The ±1 slack only removes more triples. So J is admissible in the exact sense, and μ ≤ liminf α(p)/p.

Unlike 𝕋, ℤ/p has no 2-torsion. So 2·A has exactly |A| elements, and the "½-core" of 𝕋 reappears below as the translate A + 3·2⁻¹.

## 2. The four-shift identity, and why union bounds stop at 1/4

**Prop. 2 (PROVED).** Let A be admissible, k = |A|, B = 2·A, and v := 3·2⁻¹ mod p. Then:
- B − B avoids {±1, ±2, ±4};
- |B + T| = 4k − 2|A ∩ (A+v)|;
- |A+A| ≤ p − 4k + 2|A ∩ (A+v)|.

*Proof.*
1. **Differences of A and B.**
   - The case w = y gives x − y ∉ T, so A − A avoids T.
   - The case x = w gives 2(x − y) ∉ T, so B − B avoids T.
   - Doubling the first item, B − B = 2(A − A) avoids 2T = {±2, ±4}.
2. **Pairwise intersections.** The four translates B + t (t ∈ T) have pairwise differences in {±1, ±2, ±3, ±4}. Those differing by 1, 2 or 4 are disjoint by step 1. This leaves the two pairs (B+1, B−2) and (B−1, B+2). Each has intersection of size |B ∩ (B+3)| = |A ∩ (A+v)| (dilate by 2⁻¹).
3. **Triple intersections.** Every triple of translates contains a pair with difference 1, so all triple intersections are empty. Inclusion–exclusion gives the identity.
4. **Last claim.** A + A ⊇ B is disjoint from B + T. ∎

This is the ℤ/p form of the Bonferroni bound in Prop. 2.1 of `conjecture_b_prime.md`. Here it is an *equality*, and there is no 4d term.

Verified on every admissible set for p ≤ 43 (`check_runs.py`).

**Prop. 2′ (no-go for ideas 1–3, PROVED).**
- **The family.** Let u = 3·2⁻¹ and A = {0, u, …, (k−1)u}. Then B = {0, 3, …, 3(k−1)}, and |B + T| = 2k + 2. Also A + A = B ∪ ((p+3)/2 + {0, 3, …, 3(k−2)}), so |A+A| = 2k − 1.
- **Admissibility.** The second block of A + A lies strictly between 3k − 1 and p − 2 exactly when 6k ≤ p + 3. So A is admissible, of the maximal size ⌊(p+3)/6⌋.
- **The gap.** For this A, |A+A| + |2·A + T| = 4k + 1 ≈ 2p/3. About p/3 of ℤ/p is "wasted": these are the holes of the comb A+A, and the obstruction is wrap-around geometry, not counting.
- **Consequence.** Any bound obtained only from |A+A| + |2·A + T| ≤ p, with lower bounds on the two terms that hold for all admissible sets, gives at best 4k ≤ p + 1, i.e. density 1/4. This covers ideas 1 and 2 of the brief (the dilate 2·A, components of 2·A + {0, δ}, all four signs) and idea 3 (Cauchy–Davenport/Kneser applied to these sets).
- **Exhaustive check (NUMERICAL).** For p ≤ 31 at every k, and for p = 61, 71 at k ≥ α(p) − 2, the minimum of |A+A| + |2·A+T| over admissible A equals 4k + 1 (`maxadm.c`, `RESULTS_small.txt`).
- **On 𝕋.** The analogous statement is the known "LP stuck at 1/4" (Prop. 2.4 of `conjecture_b_prime.md`).

## 3. Run structure (new, unconditional)

**Prop. 3 (PROVED).** Let A be admissible with |A| = k. Let m be the number of maximal APs of difference v ("runs"), so that m = k − |A ∩ (A+v)|. Then

  m ≤ (p + 1 − 4k)/2.

Moreover A* := v⁻¹·A is a union of m intervals of ℤ/p. It is admissible at δ* := v⁻¹ = 2·3⁻¹, which satisfies 3δ* ≡ 2. Hence ‖δ*‖_p = (p+2)/3 if p ≡ 1 (mod 3), and (p−2)/3 if p ≡ 2 (mod 3).

*Proof.*
1. Cauchy–Davenport gives |A+A| ≥ 2k − 1.
2. Prop. 2 then gives 2|A ∩ (A+v)| ≥ 6k − p − 1.
3. The dilation is an automorphism, so it preserves admissibility, and it maps runs to intervals. ∎

**Consequences.**
- At k ≥ p/5: m ≤ p/10 ≤ k/2, so runs have average length ≥ 2.
- At k ≥ μ*p: m ≤ 0.0229p ≈ 0.096k.
- So any hypothetical large admissible set is, in suitable coordinates, a union of few intervals, and the twist sits within 2/3 of p/3. That is exactly the extremal-arc geometry (d ≈ 1/3).
- The bound is tight at k ≈ p/6 for A = 3·[0, k): there m = k, and slack 0 occurs (p = 11, 17, 23, 29, 41).

**Cor. 4 (PROVED, conditional on (I_C)).** Suppose:

  (I_C) every union of m intervals in ℤ/p, admissible at a δ* with 3δ* ≡ 2, has size ≤ p/6 + Cm + O(1).

Then α(p) ≤ (1+3C)p/(6(1+2C)) + O(1), and so σ ≤ (1+3C)/(6(1+2C)).

*Proof.* Substitute m ≤ (p+1−4k)/2 into (I_C) and solve for k. ∎

- C < 3.146 improves μ*.
- C < 1/3 gives m(E) < 1/5, which closes Problem B on 𝕋.
- (I_C) is a few-arcs statement at a fixed twist ≈ 1/3. The ≤ 4-arc LP of `problem_b.md` has the same flavour, uniform in d, but not uniform in m.
- **Unproved; no proof is offered.** Small-p numerics cannot test (I_C), because α(p) = ⌊(p+3)/6⌋ makes it vacuous there.

## 4. The mechanism that works: covering a neighbourhood of 0

**Lemma 5 (PROVED; step 7 of Lemma 3.1).** Suppose W := A + A − 2·A, which never meets T, contains q·[−t, t] for some q ≠ 0. Then ‖q⁻¹‖_p and ‖2q⁻¹‖_p are both ≥ t + 1, and this forces t + 1 ≤ p/3. So t ≥ ρk − 1 implies k ≤ p/(3ρ).

- ρ = 2 is the conclusion Lemma 3.1 extracts from the 3k−4 structure.
- ρ > 1.398 already beats μ*.
- ρ > 5/3 gives 1/5.

**NUMERICAL (`wcover.c`, `RESULTS_small.txt`, `RESULTS_wcover_large.txt`).** The covering holds with ρ = 2 (t ≥ 2k − 2) for **every** admissible A once:

| p | k ≥ |
|---|---|
| 31 | 4 |
| 43 | 5 |
| 61 | 7 |
| 79 | 9 |
| 89 | 10 |

That is, from density ≈ 0.115 upward. Below this threshold it fails (for example p = 89, k = 9: t = 12 < 16).

So the conjecture "admissible and |A| ≥ c₀p ⇒ W ⊇ q·[−(2k−2), 2k−2]" with c₀ ≈ 0.12 is consistent with all data. It would imply 1/6. It is an inverse-type statement weaker than full 3k−4, since it does not ask for A to lie in a short AP. Combined with Prop. 3, it would suffice to prove it for unions of ≤ 0.1k intervals at twist ≈ p/3. **HEURISTIC:** this is the most promising route found.

## 5. Other numerics

- **α(p) (`maxadm.c`, `maxadm_big.c`, `RESULTS_small.txt`, `RESULTS_big.txt`).** α(p) = ⌊(p+3)/6⌋ for all primes 11 ≤ p ≤ 157. Before this note, exact ℤ/p data reached only p ≤ 43, and some (p, k) pairs there were not run.
  - The B&B rechecks admissibility from scratch at every node.
  - Admissible-set counts agree with an independent Python brute force (`brute_check.py`) for p = 23, 29, 31.
  - p = 163 timed out at 60 s.
- **Near-extremal sets (`enum_near.c`, p = 61, 67, 71, k ≥ α(p) − 2).** All have r ≤ 4 and minimal AP cover ≤ k + r + 1. No unstructured near-extremiser exists. "Mixed" circle sets show up here as APs of difference 2⁻¹.
- **Compute.** Total compute was under 3 minutes, plus the aborted big-p run.

## 6. Honest assessment

- Ideas 1–3 are measure/cardinality counts. They provably cannot pass 1/4 in ℤ/p (Prop. 2′), and on 𝕋 they are the LP of `conjecture_b_prime.md`.
- What separates 1/4 from 1/6 is geometric: W ⊇ a long symmetric AP. Every route to it found here (CGG, (I_C), Lemma 5 with ρ > 1.4) needs an inverse theorem at density ≈ 0.2 and doubling < 3.
- The new unconditional input is Prop. 3. Large admissible sets are unions of few runs of difference 3δ/2, so the inverse theorem is only needed for few-interval sets at twist ≈ p/3. Whether this case is easier than general 3k−4 is open.

## Scripts (`scripts/admissible_3k4/`)

| File | Content |
|---|---|
| `maxadm.c` | p < 128; max \|A\|, plus per-k minima of \|2A\|−2k, \|2·A+T\|−4k, \|2A\|+\|2·A+T\|−6k |
| `maxadm_big.c` | p < 512; max \|A\| |
| `run_big.sh` | driver for `maxadm_big` over primes 131–509 |
| `brute_check.py` | independent count of admissible sets by size |
| `check_runs.py` | verifies Props 2 and 3 on all admissible sets, p ≤ 43 |
| `enum_near.c` | structure of near-extremal sets |
| `wcover.c` | covering radius t(A) of W |
| `RESULTS_*.txt` | raw outputs |

Build with `cc -O2 -o X X.c`.

> **Tools.** The exact searches are now run with the multithreaded Rust ports in `search/` (`make search` → `target/release/<name>`, same arguments and output as the C program of the same name). The C files are kept as reference implementations; `make rust-search` checks the two agree bit-for-bit (`scripts/rust_port/VALIDATION.txt`).
