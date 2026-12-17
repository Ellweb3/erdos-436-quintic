# Review of Lavi, "Three consecutive fifth-power residues and the density of multiplicative triples"

Paper: Y. Lavi, preprint, 17 December 2026, [doi:10.5281/zenodo.25309371](https://doi.org/10.5281/zenodo.25309371) (PDF md5 `77aa23bcd26319b0f3e22f6618f1fc3a`). Claim: Λ(5,3) < ∞; more precisely, for ℓ ∈ {3, 5} every completely multiplicative g: ℕ → μ_ℓ has g(n) = g(n+1) = g(n+2) = 1 on a set of positive lower natural density.

**Status of this review.** AI-assisted (Claude), 17 December 2026. Three independent passes, one per block of sections. The statements of Tao, arXiv:1509.05422 (Cor. 1.5), Tao–Teräväinen, arXiv:1708.02610 (Thm 1.2) and Tao, arXiv:1711.04337 (Thms 1.1, 1.5) were compared with the arXiv texts. This is not an external human referee report.

## Verdict

No errors or gaps found.

| Part | Verdict | Confidence |
|---|---|---|
| §2: Prop. 2.2, Lemmas 2.1–2.6 | correct | ~90% |
| §1, §3–§5.1: Cor. 1.2, Lemmas 3.1–3.2, truncation and invariant law, Theorem C, rotation factor | correct | 80–85% |
| §5.2–§8: Prop. 5.1, Lemma 5.2, Lemma 6.1, §7 limits, Lemma 7.1 | correct | ~85% |

## Why our barrier does not apply

Our notes (`problem_b.md`, `conjecture_b_prime.md`, `freiman_circle.md`) study **one** set E with twisted progressions x + w − 2y ∈ {±d, ±2d}. There, inequality methods stop at 1/4, and density 1/5 needs a continuous 3k−4 inverse theorem at doubling about 3.

Lavi averages over the twists ±δ, ±2δ (§7, adapting the "two averages near zero" of the note in C. Davis's collection that Lavi cites as [16]: `research/erdos-436-power-residue-triples/dec-anchor.md` in 1337isnot1337/solved-conjectures at revision ddfb2194). This produces **four** sets A, B, C, D ⊆ S in a connected compact abelian group, each of measure ≥ 1/5, with **untwisted** conditions [A,S,B] = [S,A,C] = [S,B,D] = 0. The cross condition [S,A,C] = 0 gives |A_M| ≤ 1 − |S⊕C|, which leaves the slack 3/5 < m + 1/5. Tao's inverse theorem is then used only at **exact** Kneser equality, where its non-effective δ(ε) does not matter. At the boundary |S| = 2/5 the configuration is forced to be S = A ⊔ B, C = B, D = A. Exact equality gives arcs, and a rectangle at an arc endpoint gives [A,S,B] > 0.

None of our explicit families satisfies the hypotheses of Prop. 2.2: they all need a twist d ≠ 0, and every colour class has measure ≤ 0.2386. The coset colouring of ℤ/5 does satisfy them, but ℤ/5 is not connected. A cell model on 𝕋 (N = 5, 10, 15) found no solution, which is consistent with Prop. 2.2.

Consequences for this repository:
- Conjecture B′ and σ₁ < 1/5 are not needed for Λ(5,3). They remain open as questions in their own right.
- Ω(n) ≡ Ω(n+1) ≡ Ω(n+2) ≡ 0 (mod 5) holds with positive lower density: apply Lavi's Thm 1.1 to g = e(Ω/5).
- For k ≥ 7 the argument stops at Prop. 2.2. His §8 shows arcs of measure 1/k (k ≥ 6) that satisfy the three constraints (at k = 6 they touch at an endpoint), so 1/5 cannot be lowered to 1/6. This parallels our Prop. 12 barrier, and Λ(k,3) for odd k ≥ 7 is open.
- The proof gives no explicit B₀, so 3 669 607 237 ≤ Λ(5,3) < ∞.

## Minor remarks (sent to the author on 17 December 2026)

Remark 1 as sent ("items (ii) and (iii) of Theorem C are in the opposite order to Tao–Teräväinen's Theorem 1.2") was **our error** and is withdrawn: Theorem C is stated without labels and in the same order as [10, Thm 1.2]. Found by a separate verification pass the same day.

2. Lemma 7.1 is the compactness of Hilbert–Schmidt operators; it is worth saying so.
3. Lemma 2.3: when L is null, the P_L identities hold only a.e., so fixed Borel representatives should be named. The case τ ≥ 1 ("a sum at least one is impossible") is compressed.
4. Proof of Lemma 2.6, case |S⊕B| = 3/5 (sent as "Lemma 2.6(b)"): the inclusion J ⊆ I, which follows from B ⊆ S, is used but not stated.
5. §4.1: the events {Z ∈ rℤ̂} are clopen; this is used for convergence in (4.6).
