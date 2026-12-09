# (Cov_p) in ℤ/p: attempts at a strict bound σ₁ < 1/5

> **Review status (independent referee, 2026-12-09): ACCEPT WITH RESERVATIONS.** Lemma 1, Lemma 3 CORRECT.
> Prop 2 CORRECT WITH GAPS — strictness is genuine (gives σ₁ ≤ 1/5 − ε, uniform), but require ε ≤ min(ε₀, 1/30),
> (NT_ε) for all p ≥ p₀, and (Z) stated up to p/4 (or cite the μ* bound); given (Z), (NT_ε) is equivalent to the target.
> Slack implication needs Cauchy–Davenport and c₀ < 1/5 stated. "All but s runs …" → "all but at most 2s".
> **Numerical claim WRONG as stated:** "s ≥ 0.278p for k ≥ 0.15p (p ≤ 101)" fails at p=23, k=4 (s = 0.261p); 0.278 holds
> for p ≥ 41. "Min M/k 0.89" → 0.8878 (p=53, k=8). Jin 3k−3+εk citation unverified (likely Adv. Math. 216 (2007),
> AP length ≤ 2k−1+2b); not used in any proof.


Scope: prove (Cov_p) of `covering.md` §2, or an explicit unconditional ε with no admissible A ⊂ ℤ/p of size ≥ (1/5 − ε)p. Two twists throughout: A is admissible if no x, y, w ∈ A have x + w − 2y ∈ {δ, 2δ}. After dilating, δ = 1.

Scripts: `scripts/cov_zp/`. This note has **not been refereed**.

Labels: **PROVED**, **CITED** (as checked in the named repo note), **NUMERICAL** (exact enumeration), **HEURISTIC**, **FALSE**.

**Outcome.**
- **Not achieved.** There is no explicit ε and no proof of (Cov_p), not even in a sub-range.
- What is delivered:
  - a sharp split of the strict problem into (Z) plus a near-tiling exclusion (NT_ε) (§2);
  - a run/slack lemma (§1);
  - a Fourier lemma, with an explanation of why approach (C) stalls (§3);
  - new exact numerics for p ≤ 101 (§4).

Notation: k = |A|, S = A + A, B = 2·A, s := p − 2k − |S| ≥ 0 (the "slack"), and R = number of maximal runs of step 1 in S.

## 0. Summary

| # | Statement | Status |
|---|---|---|
| 1 | k ≤ R ≤ k + s. Equivalently \|A + (A ∪ (A+1))\| = \|S\| + R ≤ p − k | PROVED |
| 2 | σ₁ < 1/5 ⇐ (Z) on admissible sets with \|S\| ≤ 3k−4, together with (NT_ε): no admissible A with k ≥ (1/5−ε)p and \|S\| ≥ 3k−3. NT sets satisfy s ≤ p−5k+3 ≤ 5εp+3, and ℤ/p ∖ S = (B+1) ⊔ (B+2) ⊔ X with \|X\| = s | PROVED (reduction) |
| 3 | max_{r≠0} \|Â(r)\| ≥ k²/(p−k), which is 0.25k at μ = 1/5. Observed minima are ≥ 0.52k for k ≥ 0.12p | PROVED; NUMERICAL |
| 4 | \|S\| + R ≥ 4k − 2 for every admissible A (p ≤ 101, k ≥ 0.12p; equality at A = 3·[0,k)). But this is automatic when \|S\| ≥ 3k−2, so it has content only in the (Z) regime and gives at most σ₁ ≤ 1/5 | NUMERICAL; the remark is PROVED |
| 5 | Waste: s ≥ 0.278p for every admissible A with k ≥ 0.15p (p ≤ 101). If (W_η) "k ≥ c₀p ⇒ s ≥ ηp" held with η > 1/5, then σ₁ ≤ max(c₀, (1−η)/4) < 1/5 unconditionally. With (Z), any η > 0 suffices | NUMERICAL; implication PROVED |
| 6 | No rectification or inverse theorem applies at density 0.19–0.24 with doubling 2.19–3.3 | CITED (`freiman_circle.md` §2, `covering.md` §6) |

## 1. Run/slack lemma (PROVED)

**Lemma 1.** For admissible A:
- k ≤ R ≤ k + s;
- \|S ∪ (S+1)\| = \|S\| + R ≤ p − k.

*Proof.*
1. **Complement.** S ∩ (B + {1, 2}) = ∅. Moreover B+1 and B+2 are disjoint, since B − B = 2(A−A) ∌ ±1. So ℤ/p ∖ S = (B+1) ⊔ (B+2) ⊔ X with \|X\| = s.
2. **Every b ∈ B ends a run.** B ⊂ S and b+1 ∉ S, so distinct b give distinct runs. Hence R ≥ k.
3. **The other run ends.** Let r ∈ S be a run end not in B. Then r+1 ∉ S.
   - r+1 = b+1 would give r = b ∈ B, which is excluded.
   - r+1 = b+2 would give r = b+1 ∉ S, which is false.
   
   So r+1 ∈ X, and these points are distinct for distinct r. Hence R − k ≤ s.
4. **Size of S ∪ (S+1).** It has \|S\| + R elements, since each run gains exactly one point. ∎

## 2. Splitting the strict problem (PROVED)

**Prop. 2.** Fix ε > 0 and let A be admissible with k ≥ (1/5 − ε)p.
- If \|S\| ≤ 3k − 4, then (Z) (CGG Conj. 1.2) and Lemma 3.1 of `freiman_circle.md` give 6k ≤ p + 3. This is a contradiction for ε < 1/30 and p large.
- Otherwise \|S\| ≥ 3k − 3. Then s = p − 2k − \|S\| ≤ p − 5k + 3 ≤ 5εp + 3, and by Lemma 1, R ≤ k + 5εp + 3.

So (Z) plus (NT_ε) gives α₂(p) < (1/5 − ε)p for large p. Through Lemma 4.1 of `freiman_circle.md` this gives σ₁ ≤ 1/5 − ε. ∎

**What NT sets look like.**
- S ⊔ (B+1) ⊔ (B+2) covers all of ℤ/p except at most 5εp + 3 points.
- All but s runs of S end in B, followed by a gap of exactly 2.
- The doubling is 3 ± O(ε).

**Why the split matters.** This is the precise reason (Z) gives only ≤ 1/5 (the reservation in `covering.md`). The missing case is exactly the 3k−3 regime with a near-tiling.

What it would take to close the missing case:
- In ℤ the analogue is Freiman's 3k−3 theorem: an AP of length ≤ 2k−1, or a bi-arithmetic set. Its extension to \|2A\| = 3k−3+b with b ≤ εk is due to Jin (HEURISTIC citation, from memory, **not verified**).
- A ℤ/p version at density 1/5 would be needed. The bi-arithmetic (two-arc) branch is killed by Lemma 3.2 / §5 of `freiman_circle.md` only in the torus two-arc model.
- **(NT_ε) is open.** For p ≤ 127 it is vacuous, since α(p) = ⌊(p+3)/6⌋.

## 3. Fourier approach (C)

**Lemma 3 (PROVED).** Write Â(r) = Σ_{x∈A} e(rx/p). Then max_{r≠0} \|Â(r)\| ≥ k²/(p−k).

*Proof.*
1. **Counting.** #{x + w − 2y = c} = p⁻¹ Σ_r Â(r)² Â(−2r) e(−rc/p), and this count is 0 for c = 1.
2. **Isolate the main term.** The r = 0 term is k³/p, so |Σ_{r≠0} Â(r)² Â(−2r) e(−r/p)| = k³.
3. **Bound the rest.** The left side is ≤ M · Σ_{r≠0} |Â(r)|² = M(pk − k²), where M is the maximum in the statement. ∎

Using both twists does not help. Every combination a·e(−r) + b·e(−2r) has sup norm ≥ |a + b| at r = 0.

**Why (C) stalls (HEURISTIC).**
- The bound θ := M/k ≥ μ/(1−μ) = 0.25 at μ = 1/5 is far below the observed values (§4: ≥ 0.52, and ≥ 0.89 at k ≥ 0.15p).
- A coefficient of size 0.25k only forces a bias of A toward a half-circle after dilation. That falls well short of the rank-one Bohr covering of linear radius that (Cov_p) needs, and density increment cannot "reverse" into it.
- The identity in step 2 is the only constraint the spectrum sees. I found no way to force θ near 1 from it.

## 4. Numerics (NUMERICAL, exact)

Source: `scripts/cov_zp/src/profile.rs`, built on the shared enumerator with mode 1 (T = {1, 2}). It enumerates all A ∋ 0 admissible at {1,2}.

Each set gets three checks:
- admissibility re-checked;
- Lemma 1 checked;
- Lemma 3 checked.

There were **0 violations** for p ∈ {23, 41, 53, 67, 79, 89, 97, 101}, k ≥ ≈0.12p. Raw output is in `RESULTS_profile.txt`; the run took under 1 min.

Findings:
- **Fourier ratio.** min M/k = 0.52–0.62 at k ≈ 0.12p, and 0.89–0.95 for k ≥ 0.15p. The proven bound is ≤ 0.21 in this range.
- **|S| + R ≥ 4k − 2 always.** min(\|S\|+R−4k) = −2 at every (p, k), attained by 3·[0,k). Combined with Lemma 1 this would give 5k ≤ p + 2, i.e. only ≤ 1/5. It is also trivial when \|S\| ≥ 3k−2 (R ≥ k). So it adds nothing beyond (Z).
- **Slack.** s ≥ 0.278p for all sets with k ≥ 0.15p; the minimum is s/p = 0.278 at p = 79, k = 12. Near-tiling sets (small s) do not occur. The arc has s = p − 4k + 1 ≈ p/3.
- **The regime cannot be tested directly.** No admissible set exists above (p+3)/6 for p ≤ 127, so the interval [0.19p, 0.24p] is empty in all computable cases. Any inequality that is tight at the arc and checked numerically is checked only at density ≤ 1/6.

## 5. Assessment

- (A) The only rigidity beyond counting is Lemma 1. It pins NT sets to a near-tiling with ≈ k runs, but turning that into structure needs a 3k−3-type inverse theorem in ℤ/p at density 1/5. No such theorem exists. Rectification results (Green–Ruzsa, Lev–Smeliansky, Deshouillers–Freiman, Serra–Zémor) need density ≪ 0.1 or doubling ≤ 2.04 (`freiman_circle.md` §2).
- (B) Numerics are vacuous in the target range (§4).
- (C) Fourier gives only θ ≥ μ/(1−μ).
- The most concrete open targets are:
  - (NT_ε) together with (Z);
  - (W_η) with η > 1/5. This is a pure sumset upper bound for admissible sets, and the data give η ≈ 0.28 at c₀ = 0.15.

## Scripts (`scripts/cov_zp/`)

| file | content |
|---|---|
| `Cargo.toml`, `src/profile.rs` | build: `CARGO_TARGET_DIR=<tmp> cargo build --release --offline`; run: `profile p kmin` |
| `RESULTS_profile.txt` | raw output |
