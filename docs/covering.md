# Covering route to σ₁ < 1/5 (two twists)

> **Review status (independent referee, 2026-12-09): ACCEPT WITH RESERVATIONS.** Lemma 1 (both forms), Prop 2 logic,
> §3 ℤ/p facts, obstructions and numerics CORRECT. **One claim is WRONG:** "(Z) ⇒ (Cov) with ρ = 2" and "the Jing–Meng
> μ < 1/4 conjecture gives σ₁ < 1/5" — (Z) applies only when |2A| ≤ 3k−4, which admissibility forces only for
> k ≥ (p+4)/5; so both give only **σ₁ ≤ 1/5**, never strictly less (exactly the fixed point of §5.2). Read rows 3, 9 and §6
> accordingly. Other corrections: (Cov_p) needs its O(1) uniform in p and all large p; delete the remark "one-sided
> covering [0,L) gives 2L ≤ 1" (with a = 0 the lemma is vacuous); §5.1 sign: H is disjoint from E−t, E−2t; numerics are
> logged for primes 41–127 (not 23–37); k₁/p ranges 0.124–0.146, largest failing ratio 0.119 (p=67, k=8); p=67, k=9
> symmetric-radius failure has no witness printed. Jing–Meng arXiv:2609.27322 verified from the PDF: Thm 1.1 for
> μ(B) ≤ μ(A) ≤ η_τ (non-explicit, from Bilu), weak conclusion A ⊂ χ⁻¹(I); the μ < 1/4 statement is an expectation.
> Paper use: Lemma 1, Prop 2 as a conditional reduction, |2A| ≤ p−2|A|, the dilation counterexample, one numerical line.


Scope: σ₁ = sup_t σ(𝕋, t), where σ(𝕋, t) is the largest measure of a measurable E ⊂ 𝕋 admissible at the two twists {t, 2t}. Downstream (`torus_d2.md`, Cor. D3) needs the **strict supremum** σ₁ < 1/5.

Scripts are in `scripts/covering/`. This note has **not been refereed**.

Labels:
- **PROVED**: complete proof here, or a cited lemma of this repo.
- **CITED**: checked against the source.
- **NUMERICAL**: exact computer search.
- **HEURISTIC / FALSE**: as stated.

**Outcome.**
- (a) is **not achieved**. No unconditional improvement of σ₁ ≤ μ* = 0.23857 was found, neither for two twists nor for the four-twist σ₁⁽⁴⁾.
- What is delivered is (b) plus (c):
  - the correct two-twist covering lemma;
  - a reduction of the *strict* bound σ₁ < 1/5 to a covering statement (Cov), which is weaker than 3k−4;
  - new exact numerics: two-twist α(p) = ⌊(p+3)/6⌋ for primes p ≤ 127, and (Cov) holds with ρ = 2 at density ≳ 0.12;
  - three obstructions explaining why cheap arguments stop at μ*.

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | Two-twist covering lemma: if Z ⊇ φ_n⁻¹((−a, b)) (resp. W ⊇ q·[−a, b] in ℤ/p), then min(a+2b, 2a+b) ≤ 1 (resp. ≤ p−3). A symmetric radius is the wrong quantity for two twists | PROVED |
| 2 | (Cov) with constants c₀ < 1/5 and ρ > 5/3 implies σ₁ ≤ max(c₀, 1/(3ρ)) < 1/5. This is the strict sup, as needed downstream. The ℤ/p form (Cov_p) does the same through the transfer | PROVED |
| 3 | (Z) restricted to admissible sets implies (Cov_p) with ρ = 2. (Cov) does not need A to lie in a short AP | PROVED |
| 4 | In ℤ/p with two twists, \|A+A\| ≤ p − 2\|A\|. So at density ≥ 1/5 the doubling is automatically ≤ 3, and A+A is a union of ≥ \|A\| runs of step δ | PROVED |
| 5 | Two-twist α(p) = ⌊(p+3)/6⌋ for every prime 23 ≤ p ≤ 127. Every admissible A with \|A\| ≥ ≈0.12p has C(A) := max_q min(a+2b, 2a+b) ≥ 6\|A\| − 6, so ρ = 2 | NUMERICAL (exact) |
| 6 | The symmetric radius fails for two twists: p = 67, k = 9 has max_q min(a,b) = 13 < 2k−2 | NUMERICAL |
| 7 | No dilation-free covering: Z(E) ⊇ (−r, r) with r ≥ c·m(E) is **FALSE** | PROVED |
| 8 | Self-bootstrapping the ½-core (β ≤ σ₁) reproduces μ* exactly. No strict gain | PROVED |
| 9 | Literature, Dec 2026: Jing–Meng (arXiv:2609.27322, Sep 2026) prove 3k−4 up to doubling 3 on compact connected abelian groups, but only for small measure ≤ η_τ, which is not explicit (via Bilu). No result covers density 0.2–0.24 at doubling > 2.19 | CITED (abstract checked by me; theorem details from a sub-search reading of the PDF) |

## 1. The two-twist covering lemma (PROVED)

Notation:
- On 𝕋: Z(E) := E° + E° − 2E°. E is admissible at t ⇔ t, 2t ∉ Z(E), by Lemma 1 of `problem_b.md`.
- In ℤ/p: W(A) := A + A − 2·A. A is admissible at δ ⇔ δ, 2δ ∉ W.
- φ_n(x) = nx.

Z is **not symmetric**: −(x+w−2y) = 2y − x − w is not of the same form. It does contain the symmetric sets E°−E° (take w = y) and 2(E°−E°) (take x = w).

**Lemma 1.**
- (𝕋) If φ_n⁻¹((−a, b)) ⊂ Z(E) for some n ≥ 1 and a, b ≥ 0, then min(a+2b, 2a+b) ≤ 1.
- (ℤ/p) If q·j ∈ W for every −a ≤ j ≤ b, then min(a+2b, 2a+b) ≤ p − 3.

*Proof (ℤ/p).*
1. Let x ∈ {0, …, p−1} represent q⁻¹δ. Since δ, 2δ ∉ W, both x and 2x mod p avoid [−a, b] mod p. So b+1 ≤ x ≤ p−a−1.
2. If 2x < p, then 2x ≤ p−a−1 with 2x ≥ 2b+2, so a+2b ≤ p−3.
3. If 2x > p, then 2x − p ≥ b+1 with x ≤ p−a−1, so 2a+b ≤ p−3.

*Proof (𝕋).* The same argument applied to s = nt ∈ [b, 1−a], since t, 2t ∉ φ_n⁻¹(−a, b) ⇔ nt, 2nt ∉ (−a, b). ∎

**Remarks.**
- The arc [0, m) with t = 1/3 has Z = (−2m, 2m), so a = b = 2m and 6m ≤ 1. Equality holds at m = 1/6.
- A one-sided covering [0, L) gives only 2L ≤ 1, i.e. density 1/4 at best. Both sides are needed.
- The four-twist Lemma 5 of `admissible_3k4.md` is the case a = b.

## 2. Reduction of the strict bound (PROVED)

**(Cov).** There are c₀ < 1/5 and ρ > 5/3 with the following property. Every t and every E admissible at t with m(E) ≥ c₀ admit n ≥ 1 and a, b with φ_n⁻¹((−a, b)) ⊂ Z(E) and min(a+2b, 2a+b) ≥ 3ρ·m(E).

**Prop. 2.** (Cov) ⇒ σ₁ ≤ max(c₀, 1/(3ρ)) < 1/5.

*Proof.* Lemma 1 gives 3ρ·m(E) ≤ 1 for every E with m(E) ≥ c₀. ∎

Because the constants are uniform, this gives the **supremum** bound that `torus_d2.md` §5 needs, not just m(E) < 1/5 for each set.

**(Cov_p).** The same, for A ⊂ ℤ/p admissible at {δ, 2δ} with |A| ≥ c₀p: C(A) ≥ 3ρ|A| − O(1).

(Cov_p) gives α₂(p) ≤ max(c₀p, p/(3ρ)) + O(1). Then `freiman_circle.md` Lemma 4.1, which uses only the two twists, gives σ₁ ≤ max(c₀, 1/(3ρ)).

The dilation n is unavoidable (row 7). If E = φ_n⁻¹([0, m)) is admissible at t with nt = 1/3, then Z(E) = φ_n⁻¹((−2m, 2m)). Its component at 0 is (−2m/n, 2m/n), so no bound r ≥ c·m(E) can hold uniformly in n.

**Prop. 3 ((Z) ⇒ (Cov_p)).** Suppose A is admissible and has the 3k−4 structure of Lemma 3.1 of `freiman_circle.md`. Steps 4–6 of that proof give W ⊇ q·[−(2k−2), 2k−2]. Hence C(A) ≥ 6k − 6 (ρ = 2).

(Cov_p) asks only for this covering conclusion, not for A to lie in a short AP. So it is formally weaker than (Z) on admissible sets. It is still an inverse-type statement, and no proof is offered.

## 3. What admissibility adds in ℤ/p (PROVED)

Normalise δ = 1, and write S = A+A and B = 2·A.
- B ⊂ S.
- S ∩ (B + {1, 2}) = ∅. This is exactly admissibility.
- B − B = 2(A−A) avoids {1, 2} (case x = w). So B+1 and B+2 are disjoint, and |(B+1) ∪ (B+2)| = 2k.

Consequences:
- **|S| ≤ p − 2k.** At k ≥ p/5 this gives |2A| ≤ 3k, so admissible sets at density ≥ 1/5 automatically sit in the 3k−4 regime (strictly once k > (p+4)/5). Cauchy–Davenport gives only k ≤ (p+1)/4.
- With CGG Thm 1.4, |2A| ≤ p − 2k ≤ (2+α)k − 3 ⇔ k ≥ (p+3)/(4+α). This recovers μ* exactly, so the two-twist ℤ/p route equals Thm 4.2 and gives nothing more.
- **Runs.** Each b ∈ B is the right end of a maximal run of S (b ∈ S, b+1 ∉ S). So S is a union of ≥ k intervals of step δ, with total length ≤ p − 2k. For the extremal A = 3·[0, k) there are 2k−1 runs.

  This "many runs" property is the extra rigidity an admissible-specific inverse theorem could use: a sumset with ≥ k components and doubling < 3. Turning it into (Cov_p) is **open**.

## 4. Numerics (NUMERICAL, exact)

`scripts/covering/wcover2` (Rust, on the shared `erdos436-search` enumerator with mode T = {1, 2}):
- It enumerates **all** A ∋ 0 with |A| ≥ kmin admissible at {1, 2}. Translation is WLOG; dilation is used to fix δ = 1.
- For each A it reports C(A) = max_q min(a+2b, 2a+b) and the symmetric radius max_q min(a, b).
- Cross-checked against the independent brute force `brute2.py` (counts and min C) at (p, k) = (23,4), (31,4), (31,5), (37,5), (37,6): identical.

Raw output: `RESULTS_wcover2.txt` (p ≤ 103) and `RESULTS_wcover2_big.txt` (p = 107–127).

Results:
- **Max |A| = ⌊(p+3)/6⌋** for every prime p tested, 23 ≤ p ≤ 127 (p = 127: 21 = ⌊130/6⌋, 3.7·10⁶ sets enumerated). The referee's earlier check reached p ≤ 61.
- **C(A) ≥ 6k − 6 for every admissible A** once k ≥ k₁(p). The minimum is attained by A = 3·[0, k):

| p | 41 | 53 | 59 | 67 | 71 | 79 | 89 | 97 | 101–127 |
|---|---|---|---|---|---|---|---|---|---|
| k₁ | 6 | 7 | 8 | 9 | 9 | 10 | 11 | 12 | ≤ 0.13p (first k run) |

  So k₁/p ≈ 0.12–0.13. Below k₁ there are failures, e.g. p = 89, k = 10: C = 48 < 54. The weaker threshold C ≥ 5k (ρ = 5/3) also holds from the same k on.
- **Symmetric radius.** max_q min(a, b) < 2k−2 occurs well above k₁ (p = 67, k = 9: 13; p = 113, k = 15: 26 < 28; p = 127, k = 16: 25 < 30). The four-twist "symmetric ρ = 2" pattern of `admissible_3k4.md` does not carry over; C is the right two-twist quantity.

So (Cov_p) with c₀ ≈ 0.13 and ρ = 2 is consistent with all data. It would give σ₁ = 1/6.

Compute: under 30 s for p ≤ 127, at normal priority. The background `maxadm_big` sweep was not touched.

## 5. Obstructions (why cheap arguments stop)

1. **Measure counts (PROVED, known).** The disjoint families F ⊔ (G+t) ⊔ (G+2t) (Theorem A) and H ⊔ (E+t) ⊔ (E+2t), with H = 2E − E and m(H) ≥ 3m − β by Raikov, give 6m ≤ 1 + 2β and 5m ≤ 1 + β. With β ≤ m both stop at 1/4, matching `conjecture_b_prime.md` Prop. 2.4.
2. **½-core bootstrap gives nothing strict (PROVED).**
   - E ∩ (E+½) is ½-periodic and admissible at t. So its image under D is admissible at 2t, and β ≤ σ₁.
   - Feeding β ≤ s := σ₁ into 2β ≥ (6+α(μ))μ − 1 (Thm 4.2) and letting μ → s gives (4+α(s))s ≤ 1, i.e. μ* again.
   - Iterating the cores: g(x) = ((6+α(x))x − 1)/2 has g(x) < x for x < μ*. The lower bounds on β_k therefore decay, and no contradiction arises.
   - Under (Z), the analogous recursion gives 1/5 − β ≤ (7/2)(1/5 − μ). Its fixed point is exactly 1/5, so it yields σ₁ ≤ 1/5 but never < 1/5. **This is why (Z) alone does not give the strict sup, and why a uniform (Cov) is the right hypothesis.**
3. **No dilation-free covering**, as shown in §2. Any proof must produce a rank-one Bohr set, which is inverse-theorem strength.

## 6. Literature update (CITED)

- **Y. Jing, Y. Meng, *Geometric lifting and Freiman's 3k−4 theorem in compact connected abelian groups*, arXiv:2609.27322 (23 Sep 2026).**
  - Title, authors and abstract were checked by me.
  - Abstract: a compact set of small Haar measure with doubling below 3 lies in a one-dimensional Bohr set of bounded measure, answering Christ–Iliopoulou.
  - Per the sub-search reading of the PDF, Thm 1.1 needs μ(A) ≤ η_τ, with η depending on Bilu's non-explicit constant. Its conclusion is the **weak** form A ⊂ χ⁻¹(I) with μ(I) ≤ μ(A+A) − μ(A).
  - The authors expect the theorem to hold for all μ(A) < 1/4 with doubling < 3. That conjecture, with the strong form (or any n odd, Remark 2 of `freiman_circle.md`), would cover our range [0.2, 0.24] and give σ₁ < 1/5 via §2/Lemma 3.2.
- Nothing newer than CGG arXiv:1909.07967 (doubling 2.19 at density 1/5) or Grynkiewicz arXiv:2402.15028 (Mathematika 71(3), 2025) for ℤ/p was found.
- No "sumset contains a long AP/Bohr set with radius linear in density at doubling < 3, density 1/5" result was found. This search is not exhaustive; citation-index lookups were rate-limited.
- The table in `freiman_circle.md` §2 otherwise stands.

## Scripts (`scripts/covering/`)

| file | content |
|---|---|
| `Cargo.toml`, `src/wcover2.rs` | two-twist covering search; standalone crate depending on `../../search`. Build: `CARGO_TARGET_DIR=<tmp> cargo build --release --offline`; run: `wcover2 p kmin` |
| `brute2.py` | independent brute force (`python3 brute2.py p k`) |
| `RESULTS_wcover2.txt`, `RESULTS_wcover2_big.txt` | raw outputs |
