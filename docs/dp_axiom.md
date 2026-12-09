# The per-prime dilation axiom (D_p) and Bohr models with a p-adic clock

> **Review status (independent referee pass, 2026-12-09): accept with reservations.**
> - Theorem 4 and the k ≥ 6 corollary are **correct**, with every axiom checked literally (c_q = c_p = 0). The rational spectrum is all of ℤ[1/3]/ℤ (divisible, so FLR is respected); still to be written out: measurability of a mod 3^m globally across components. Note the barrier holds for **k ≥ 6**, not only k ≥ 7.
> - The family uses the **lowest** non-zero base-p digit, not the leading one; rename it accordingly.
> - "The main question is reduced to Problem B" is **withdrawn**. A negative answer to Problem B rules out only LD(3,1); LD(p,s), other twisted-Bohr models and non-Bohr processes remain open. LD(3,1) at k = 5 is equivalent to the condition {±d, ±2d} ⊂ B_c with all four signs; "d, 2d ∈ B_S" is only necessary.
> - Problem B search: in balanced mode only N ∈ {5, 10, …, 35} are meaningful (cap = N//5); d is restricted to (1/N)ℤ, and the search is 1-dimensional. This is evidence, not a theorem.
> - The bound m(S) ≤ 1/4 needs essential sumsets / a Lebesgue density argument (disjointness holds up to null sets).
> - **New:** under colour-rotation invariance (R) the constants c_q are redundant, so the axioms never see the values g(q). This is why a barrier exists so cheaply.
> - "Must use 1/5 > 1/6 quantitatively" overstates; what is proved is only that the axioms fail to force runs for every k ≥ 6.


Scope: the Question at the end of paper §6 (axioms (S), (D_q), (D_p), (R), (P) on ℤ_p × (ℤ/5)^ℤ), Example E of `kneser.md` §2, and the open "G-equation" of `kneser.md` §3.

Labels:
- **PROVED**: a complete proof is given here.
- **MODEL**: proved, but only for the stated class of processes.
- **NUMERICAL**: computer evidence, stdlib Python; scripts are in `scripts/dp_axiom/`.
- **CONJECTURE / HEURISTIC / FALSE**: as stated.

None of this has been refereed.

**Standing caveat (task 4).** Everything below concerns abstract processes that satisfy the Question's axioms. We do not know whether a logarithmic Furstenberg system of a non-pretentious g with p-adic rational spectrum satisfies (D_q) or (D_p) prime by prime. FH Thm 3.8 gives only an average over primes. A run-free process satisfying the axioms is therefore a *barrier for the axiomatic method*. It is not a counterexample to Erdős #436. Likewise, a proof that the axioms force runs would prove nothing about g until (D_q) and (D_p) are established for Furstenberg systems.

---

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | Composition of the dilation axioms: aligned step-m progressions have density p^{−v_p(m)}·P(run) | PROVED |
| 2 | Example E violates (D_2) exactly: P(a ∈ 2ℤ_2, X_0=X_2=X_4) = 1/20, but (D_2) forces 0 | PROVED + NUMERICAL |
| 3 | **Theorem 1.** Bohr model, *arc* colouring ⌊5{·}⌋, any prime p, any measurable p-adic twist φ (mixtures, deterministic ℤ/5 component and several frequencies via a character all allowed): run-free + (D_2) is impossible if p ≠ 5; for p = 5 also add (D_5) | PROVED (MODEL) |
| 4 | New example Q (p = 5): run-free, satisfies (S), (R), (P) and (D_q) for all q ≠ 5, violates (D_5) only. So D_5 in Thm 1 cannot be dropped, as E shows for D_2 | PROVED + NUMERICAL |
| 5 | **Theorem 2.** Any colouring of any torus: if the zoomed second differences of φ at 0 flatten, (D_p) + run-free is impossible. Covers locally constant (finite-clock), continuous and polynomial φ | PROVED (MODEL) |
| 6 | **Theorem 3.** The "G-equation" of `kneser.md` §3 is settled for *all* D and all colourings: exact affine dilation forces φ = character + completely multiplicative, hence runs | PROVED (MODEL) |
| 7 | **Theorem 4.** The leading-digit family LD(p,s) satisfies *every* axiom exactly. For LD(3,1), run-free ⇔ Problem B: some balanced colouring c and some d ∈ 𝕋^D have ±d, ±2d ∈ B_c | PROVED |
| 8 | **Corollary 5.** For every k ≥ 6, LD(3,1) with the k-arc colouring and d = 1/3 is run-free and satisfies all k-analogues of the axioms. So the axioms **do not** force runs for k = 7, 9, … | PROVED + NUMERICAL |
| 9 | For k = 5, Problem B has no solution among interval-union colourings of 𝕋 at resolution N ≤ 35 (exhaustive), and none even without balance for N ≤ 30. With 6 colours, solutions appear at once | NUMERICAL |
| 10 | Conjecture B: if m(S) > 1/6, then {d, 2d} ⊄ B_S. This would rule out LD(3,1) for k = 5 | CONJECTURE |

The main question remains open. It is reduced to a concrete additive-combinatorics problem on tori (Problem B), and that problem is sharp in the number of colours:
- 6 or more colours: solvable;
- 5 colours: no solution found.

Any positive answer to the paper's Question must therefore use the density 1/5 > 1/6 quantitatively. A "soft" argument from (S), (D), (R), (P) alone cannot work, because it would also apply to k = 7.

---

## 1. Formalising (D_p) (PROVED)

**Setting.**
- Ω = ℤ_p × (ℤ/5)^ℤ, and ν is a law on Ω.
- σ(a, X) = (a+1, (X_{h+1})_h) is the shift.
- τ_c(a, X) = (a, X + c) is the colour shift.
- For m ∈ ℕ, set Ω_m = {a ∈ p^{v_p(m)} ℤ_p}, which is "m | n" seen through the clock.
- On Ω_m define Dil_m(a, X) = (a/m, (X_{mh})_h). Here a/m ∈ ℤ_p because v_p(a) ≥ v_p(m).

**Axioms.**
- (D_q), for a prime q ≠ p: Ω_q = Ω, and (Dil_q)_* ν = (τ_{c_q})_* ν.
- (D_p): (Dil_p)_*(ν|_{Ω_p}) / ν(Ω_p) = (τ_{c_p})_* ν, where ν(Ω_p) = 1/p by (S).

In g-language, n ↦ (n mod p^∞, (g(n+h))_h). Both axioms say g(mn' + mh) = g(m)·g(n'+h), read on the event m | n. For q ≠ p, the event q | n is invisible to the clock, so conditioning on it is assumed harmless.

**Lemma 1.1 (composition).** If (D_q) holds for every prime q | m (with (D_p) when q = p), then (Dil_m)_*(ν|_{Ω_m}) = ν(Ω_m)·(τ_{c_m})_* ν with c_m = Σ_{q^e ∥ m} e·c_q.

*Proof.* Induct on m = q·m'. We have Dil_m = Dil_{m'} ∘ Dil_q, and a ∈ Ω_m ⇔ (a ∈ Ω_q and a/q ∈ Ω_{m'}). The second condition is a condition on the first coordinate of the image, and τ_c does not move that coordinate. Dil_{m'} commutes with τ_c. ∎

**Corollary 1.2.** P(a ∈ Ω_m, X_0 = X_m = X_{2m}) = p^{−v_p(m)}·P(X_0 = X_1 = X_2). The same holds conditionally: for Borel A ⊂ ℤ_p, the event {a/m ∈ A} on the left matches {a ∈ A} on the right.

So in a run-free model, **no monochromatic 3-AP of step m starts at a clock-position divisible by m**. This is the only consequence of (D) used in §§3–5. It is the per-prime information that FH's averaged identity loses, as noted in `kneser.md` §2.

## 2. Example E violates (D_2) (PROVED, NUMERICAL)

Definition: X_n = ⌊5{θ + nα + φ(a+n)}⌋ with φ(x) = −[x odd]/4, a Haar on ℤ_2, and θ, α Haar on 𝕋.

Use the twist second difference F(x, h) = φ(x) − 2φ(x+h) + φ(x+2h).
- **Odd h.** F(x, h) ≡ 1/2 for all x, so no runs.
- **h = 2^k with k ≥ 1.** F(x, 2^k) = 0, so step-2^k progressions are pure rotations.
- **Exact value.** By (3.1) below, P(a ∈ 2^kℤ_2, X_0 = X_{2^k} = X_{2^{k+1}}) = 2^{−k}·N(0) = 2^{−k}/10, while Cor. 1.2 demands 0. For k = 1 this is **1/20 versus 0**.

(D_q) for odd q holds exactly: qα is Haar, and (qh + a) has the same parity as (h + a/q).

| Check (Monte Carlo) | Result |
|---|---|
| P(a even, X_0=X_2=X_4) | 0.0493 (exact 0.05) |
| total-variation (TV) distance between window laws, q = 3 | 0.012, at noise level 0.014 |
| TV for q = 2 | 0.88 |

## 3. The Bohr-with-clock class 𝓑

**Definition of 𝓑.**
- K = 𝕋^D, and c : K → ℤ/5 is measurable with colour classes E_j of measure 1/5.
- θ and α are Haar on K, a is Haar on ℤ_p, ω is an auxiliary random parameter, and all are independent.
- φ : ℤ_p × W → K is measurable.
- X_n = c(θ + nα + φ_ω(a+n)), optionally replaced by X + U with U uniform on ℤ/5 and independent.

**Automatic properties.**
- (S) holds via (θ, a) ↦ (θ+α, a+1).
- (P) holds because θ and θ + rα are independent Haar.
- (R) holds after the U-randomisation, which preserves (S), (D) and (P).
- So in 𝓑 only "no runs", (D_q) and (D_p) carry information.

**Basic formula.** Put Δ²_hφ(x) = φ(x) − 2φ(x+h) + φ(x+2h), z = θ + φ(x) and s = hα + φ(x+h) − φ(x). The pair (z, s) is Haar on K² given (a, ω), and the three points are z, z+s, z+2s+Δ²_hφ(x). Hence

  P(X_0 = X_h = X_{2h} | a = x, ω) = N_c(Δ²_h φ_ω(x)),   N_c(Δ) = Σ_j ∫∫ 1_{E_j}(z) 1_{E_j}(z+s) 1_{E_j}(z+2s+Δ) dz ds.  (3.1)

- N_c is continuous (L¹-continuity of translation).
- N_c(0) > 0 (Roth/Furstenberg on K).
- B_c := {N_c = 0} is closed and misses a neighbourhood of 0.

**Proposition 3.2 (★).** In 𝓑, if the model is run-free and satisfies (D) at the primes dividing m, then Δ²_m φ_ω(x) ∈ B_c for a.e. (x, ω) with x ∈ p^{v_p(m)} ℤ_p. *Proof:* Cor. 1.2 and (3.1). ∎

**Arc colouring.** For c(z) = ⌊5{z}⌋ on 𝕋, B_c = I := {Δ : ‖Δ‖ ≥ 2/5} = [2/5, 3/5].
- The real second difference y_0 − 2y_1 + y_2 of three points in one arc [j/5, (j+1)/5) ranges over the open interval (−2/5, 2/5). That interval injects into 𝕋.
- For ‖Δ‖ < 2/5 the solution set is open and non-empty.

## 4. Theorem 1: arcs are excluded for every p and every φ (PROVED, MODEL)

**Theorem 1.** Let X ∈ 𝓑 have D = 1 and the arc colouring, with any prime p, any measurable φ_ω and any auxiliary ω. If X is run-free, then (D_2) fails, or p = 5 and (D_5) fails.

The theorem uses (D_2), and also (D_5) when p = 5, but none of (R), (P) or the other (D_q).

*Proof.* Fix ω and write G(x) = Δ²_1φ(x).

1. **Step-1 and step-2 constraints.** No runs gives G(x) ∈ I a.e. Let 𝒳 = ℤ_p if p ≠ 2 and 𝒳 = 2ℤ_2 if p = 2. By (★) with m = 2, Δ²_2φ(x) ∈ I for a.e. x ∈ 𝒳. The identity (S²−1)² = (S−1)²(1+S)² gives

     Δ²_2φ(x) = G(x) + 2G(x+1) + G(x+2).

2. **Sum-of-four lemma.** Take representatives t_i ∈ [2/5, 3/5]. Then t_0 + 2t_1 + t_2 ∈ [8/5, 12/5], and its class lies in I only at the two endpoints. These occur only if t_0 = t_1 = t_2 = 2/5 or t_0 = t_1 = t_2 = 3/5. Hence G(x) = G(x+1) = G(x+2) ∈ {2/5, 3/5} for a.e. x ∈ 𝒳.

3. **G is constant.** Translation by 1 on ℤ_p, or by 2 on 2ℤ_2, is ergodic. So G ≡ v ∈ {±2/5} a.e. For p = 2 this holds on 2ℤ_2 first and then on 1+2ℤ_2 via G(x+1) = G(x).

4. **Case p ≠ 5.** Set ψ = φ(·+1) − φ. Then ψ(x+1) = ψ(x) + v, so e(ψ) is an eigenfunction of the odometer on ℤ_p with eigenvalue e(v) of order 5. The odometer's eigenvalues are the p-power roots of unity, a contradiction.

5. **Case p = 5.** Iterating (S^m−1)² = (S−1)²(1+…+S^{m−1})² gives Δ²_mφ ≡ m²v. In particular Δ²_5φ ≡ 25v = 0 ∉ I. This contradicts (★) for m = 5, which is (D_5). ∎

**Scope.**
- *Deterministic component.* A component P(a+n) ∈ ℤ/5 is included, because ⌊5{z + P/5}⌋ = ⌊5{z}⌋ + P.
- *Several frequencies.* α ∈ 𝕋^D with colouring ⌊5{ξ·z}⌋ is included, because ξ·α is Haar on 𝕋.
- *Relation to the referee's note.* The referee's note settled 1-D arcs only under M2's *affine* hypothesis. Theorem 1 works at the level of laws, for arbitrary measurable twists.

**Example Q (p = 5; sharpness of Theorem 1).** X_n = ⌊5{θ + nα + u(a+n)(a+n−1)/5}⌋ with u uniform on {±1} and a Haar on ℤ_5.
- *No runs, pointwise.* Δ²_1φ = 2u/5 ∈ ∂I.
- *(D_q) holds for every q ≠ 5.* We have φ_u(qy) = φ_{uq²}(y) + u(q²−q)y/5. Here q² ≡ ±1 permutes the two values of u, and the linear term is absorbed by (θ, α).
- *(D_5) fails.* Δ²_5φ = 0, so P(a ∈ 5ℤ_5, X_0 = X_5 = X_{10}) = 1/50 instead of 0.

| Check for Q (Monte Carlo) | Result |
|---|---|
| P(run) | 0 |
| aligned step-5 mono density | 0.0197 |
| TV for q = 2, 3, 7 | 0.020–0.022 (noise 0.018) |
| TV for q = 5 | 0.75 |

Like E, Q has a finite clock and so a non-divisible spectrum; see the referee note in `kneser.md`.

## 5. Theorem 2: flattening at 0 is excluded for every colouring (PROVED, MODEL)

**Theorem 2.** Let X ∈ 𝓑 have any D and any colouring c, and let φ_v(y) := φ(p^v y). Suppose that along some subsequence of v, Δ²_1 φ_v → 0 in measure on ℤ_p (for a set of ω of positive probability). Then (D_p) and run-freeness are incompatible.

*Proof.* (★) with m = p^v says Δ²_1φ_v(y) = Δ²_{p^v}φ(p^v y) ∈ B_c a.e. But B_c is closed and misses a neighbourhood of 0. ∎

The hypothesis holds when φ factors through a mod p^k (a finite clock, recovering the referee's lemma inside 𝓑). It also holds when φ is continuous at 0, or a polynomial phase. Both E and Q fall under it.

**Consequence.** A counterexample in 𝓑 needs a twist that is self-similar, not flat, at 0. That is exactly what (D_p) "in law" suggests.

## 6. Theorem 3: the G-equation of `kneser.md` §3 (PROVED, MODEL)

**Hypothesis (M2).** φ is deterministic, and for every prime q (including p), φ(qx) − φ(x) = A_q + λ_q x. Here λ_q ∈ (ℚ_p/ℤ_p)^D, so x ↦ λ_q x is a continuous character.

**Theorem 3.** Assume (M2), with any D and any colouring. Then φ = const + μx + M a.e., where:
- μ ∈ (ℚ_p/ℤ_p)^D;
- M is completely additive on ℤ_p∖{0};
- M|_{ℤ_p^×} is a continuous homomorphism with finite image.

Consequently the process has runs (Prop. M1). The open question at the end of `kneser.md` §3 therefore has a negative answer in full generality, not only for 1-D arcs.

*Proof.*
1. **Extend the affine relation to all units.**
   - Composition extends the affine relation to all m ∈ ℕ.
   - u ↦ φ(u·) is continuous from ℤ_p^× into L⁰.
   - Affine functions form a closed set: distinct characters are orthogonal, so in a convergent sequence λ eventually stabilises.
   - Hence φ(ux) − φ(x) = A_u + λ_u x for every unit u, and the pair (A_u, λ_u) is unique.
2. **Cocycle identity.** Expanding φ(uvx) in two orders gives (v−1)λ_u = (u−1)λ_v and A_{uv} = A_u + A_v.
   - For p odd, take u_0 = 2, so that u_0 − 1 is a unit. Then μ := λ_2 satisfies λ_v = (v−1)μ for all v, including v = p.
   - For p = 2, take v = 2 directly: λ_u = (u−1)λ_2.
3. **Remove the character.** φ' := φ − μx satisfies φ'(mx) = φ'(x) + A_m.
   - On units, by Fubini, φ' = c_0 + Ã(u) a.e., with Ã the continuous extension of A. A continuous homomorphism from a profinite group into 𝕋^D has finite image.
   - Then φ'(p^k u) = c_0 + kA_p + Ã(u).
4. **Runs (M1).** Δ² kills c_0 + μx.
   - *p odd.* At x = p^N t with t ∈ 2^{−1} ker Ã and N ≥ s, Δ²_1φ(x) = N·A_p, which comes arbitrarily close to 0 for infinitely many N. Then N_c > 0 on a set of positive measure.
   - *p = 2.* Take t ≡ 1 mod 2^s; then Δ²_1φ = (N+1)A_2. ∎

**Why mixtures matter.** Q and LD below satisfy (D_q) *in law* only because the dilation permutes an auxiliary parameter (u, or ε). That escapes (M2), but Theorems 1 and 2 still catch Q.

## 7. The leading-digit family: every axiom holds (PROVED)

**Definition of LD(p, s).**
- Let ℓ(x) = x·p^{−v_p(x)} mod p^s ∈ (ℤ/p^s)^×.
- Let C : (ℤ/p^s)^× → K, and let u be uniform on (ℤ/p^s)^×.
- X_n = c(θ + nα + C(u·ℓ(a+n))), followed by +U for (R).

**Theorem 4.** For any balanced colouring c of any torus, LD(p,s) satisfies (S), (P), (R), (D_q) for all q ≠ p with c_q = 0, and (D_p) with c_p = 0, all **exactly**.

*Proof.*
- (D_p): ℓ(p y) = ℓ(y), and pα is Haar.
- (D_q): ℓ(q y) = q̄·ℓ(y), and u·q̄ is again uniform.
- (S), (P), (R): as in §3. ∎

Note that ℓ is completely multiplicative: n ↦ ℓ(n) is the p-adic "unit-part character".

**Run-freeness of LD.** LD is run-free ⇔ every admissible second difference lies in B_c.

**LD(3,1).** Take C(1) = 0 and C(2) = εd with ε = ±1 (u = 2 swaps the two values up to a constant). The three cases are:

| x mod 3 | leads of (x, x+1, x+2) | twists Δ²_1 φ |
|---|---|---|
| 0 | (t, 1, 2), t uniform in {1, 2} | d, 2d |
| 1 | (1, 2, t) | −2d, −d |
| 2 | (2, t, 1) | d, −d |

Hence:

> **LD(3,1) is run-free ⇔ (Problem B)** some balanced 5-colouring c of a torus and some d satisfy ±d, ±2d ∈ B_c.

A solution of Problem B would answer the paper's Question **negatively**: a Sawin-type barrier.

**LD(2, s) always has runs.** At x = 2y with y ≡ −1 mod 2^s, the leads of x and x+1 coincide and the lead of x+2 is uniform. So a zero twist occurs with positive probability.

**Corollary 5 (k ≥ 6) (PROVED; NUMERICAL check).** Use the k-arc colouring, for which B = {‖Δ‖ ≥ 2/k}, and take d = 1/3.
- The twists are ±1/3, and ‖1/3‖ = 1/3 ≥ 2/k.
- So LD(3,1) is pointwise run-free and satisfies the k-analogue of every axiom of the Question.

For odd k ≥ 7, the axiomatic route cannot force runs.

| Check for k = 7 (Monte Carlo) | Result |
|---|---|
| P(run) | 0 |
| aligned step-3 and step-9 mono density | 0 |
| TV for q = 2, 3, 5, 7 | 0.021–0.027 (noise 0.026) |

**For k = 5 with arcs.** The same twists give P(run) = 5·N_{1/3}(arc) = 5·∫_{2/15}^{1/5} (y − 2/15)/2 dy = **1/180**. Monte Carlo gives 0.00539, consistent with Theorem 1.

## 8. Problem B for k = 5 (NUMERICAL, CONJECTURE)

**Elementary facts (PROVED).** Suppose d, 2d ∈ B_S (same set S). Then:
- S, S+d and S+2d are pairwise disjoint;
- 2S, 2S+d and 2S+2d are pairwise disjoint;
- (S+S) ∩ (2S + {d, 2d}) = ∅.

Hence m(S+S) + 2m(2S) ≤ 1, and Raikov–Macbeath gives m(S) ≤ 1/4. This does not exclude 1/5. Arcs, and pull-backs of arcs by characters, need m(S) ≤ 1/6.

**Exact search (NUMERICAL).** Colourings are unions of cells [i/N, (i+1)/N), and d = δ/N.
- *Criterion.* For such colourings the condition is exact: Δ ∈ B ⇔ {Δ−1, Δ, Δ+1}·(1/N) ∩ T_disc = ∅. The search is a depth-first search (`csp.py`, `csp2.py`).
- *Balanced 5-colourings.* No solution for any N ≤ 35 and any δ. For N = 40 and 45, some δ timed out.
- *Unbalanced 5-colourings.* No solution for N ≤ 30.
- *Sanity check.* The single twist N/2 recovers the arc colouring.
- *6 and more colours.* With 6 colours there are solutions at N = 30 (e.g. 6 arcs with d = 1/3), and with 8 and 10 colours many more.
- *2-D grids.* At N = 12 the results are inconclusive: 2 infeasible, 5 timeouts (`csp2d.py`).

**Conjecture B.** If S ⊂ K (compact connected abelian) has m(S) > 1/6, then {d, 2d} ⊄ B_S for every d.
- This would exclude LD(3,1) for k = 5.
- It is a Kneser/Freiman-type statement, with arcs at L = 1/6 extremal. It needs an inverse theorem at doubling about 3, which is beyond current continuous-Freiman results on 𝕋.
- Other LD(p, s) and general (★)-solutions with non-arc colourings are **open**.

## 9. Answer to the main question

1. **Within 𝓑, (D_p) is decisive.** The arc colouring is excluded for all p and all twists (Theorem 1).
2. **Excluded for any colouring:** finite clocks, flat twists (Theorem 2), and exact affine dilation (Theorem 3).
3. **What survives.** Only colourings that are not arc-like, with self-similar twists whose dilation acts on hidden parameters.
4. **The simplest survivor is exactly Problem B.** It is solvable for k ≥ 6 colours (Cor. 5), so the axioms alone do not force runs. For k = 5 no solution is known, and the numerics and Conjecture B suggest none exists.
5. **No counterexample to the paper's Question was found.**

**Scripts.** All are in `scripts/dp_axiom/`. Total compute was about 15 minutes.
- `sim.py`, `sim2.py`: Monte Carlo for E, Q and LD.
- `csp*.py`, `search1.py`: the Problem B search.
