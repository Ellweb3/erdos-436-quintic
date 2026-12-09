import Erdos436.Pretentious

/-!
# Erdős problem 436: labelings that pretend to be a character

We strengthen `Erdos436.run_of_character_labeling_off_finite` to an infinite exceptional set:
if the completely additive labeling `f : ℕ → ZMod k` (`k` odd) agrees with a character `ψ`
modulo `Q` at every prime `p ∤ Q` outside a set `B` with `∑_{p ∈ B} 1/p < ∞`, then `f`
vanishes at three consecutive positive integers.

Proof (existence version of the sieve in `docs/pretentious.md`):
* choose `y` with `∑_{p ∈ B, p > y} 1/p < 1/6`; put `N₀ = 2 Q y!` and `C = N₀^k`;
* look at `t = 1 + N₀ s`, `n = C t - 1`, `n + 1 = C t`, `n + 2 = C t + 1` for `s < X`;
  these are `≡ ±1` modulo every prime dividing `N₀` (in particular every prime `≤ y`);
* for a prime `p ∤ N₀`, each of the three linear forms in `s` is divisible by `p` for at most
  `X / p + 1` values `s < X`;
* summing over the relevant primes `p ∈ B`, `y < p ≤ M` (`M` bounds the three numbers):
  `∑ 3 X / p < X / 2`, and the number of such primes is at most `Z + 1 + M ε` where `Z` is
  a second cut-off with `∑_{p ∈ B, p > Z} 1/p < ε`; choosing `ε ≈ 1 / (C N₀)` and `X ≈ 12 Z`
  shows that some `s < X` survives. No prime number theorem is needed.
-/

open Multiplicative

namespace Erdos436

/-- `eq_char_of_good` for an arbitrary (possibly infinite) exceptional set `B`. -/
lemma eq_char_of_good_set {k Q : ℕ} (f : ℕ → ZMod k)
    (hf : ∀ a b : ℕ, 1 ≤ a → 1 ≤ b → f (a * b) = f a + f b)
    (ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k)) (B : Set ℕ)
    (hψ : ∀ (p : ℕ) (hp : p.Prime) (hpQ : ¬ p ∣ Q), p ∉ B →
      f p = toAdd (ψ (ZMod.unitOfCoprime p ((Nat.Prime.coprime_iff_not_dvd hp).2 hpQ)))) :
    ∀ n : ℕ, 1 ≤ n → (∀ p : ℕ, p.Prime → p ∣ n → p ∉ B) →
      ∀ h : n.Coprime Q, f n = toAdd (ψ (ZMod.unitOfCoprime n h)) := by
  intro n
  induction n using Nat.recOnMul with
  | zero => intro h; omega
  | one =>
    intro _ _ h
    have h1 : f 1 = 0 := by
      have := hf 1 1 le_rfl le_rfl
      simp only [mul_one] at this
      exact left_eq_add.mp this
    have hu : ZMod.unitOfCoprime 1 h = 1 := by ext; simp
    rw [h1, hu, map_one, toAdd_one]
  | prime p hp =>
    intro _ hB h
    exact hψ p hp ((Nat.Prime.coprime_iff_not_dvd hp).1 h) (hB p hp dvd_rfl)
  | mul a b iha ihb =>
    intro hab hB h
    have ha : 1 ≤ a := Nat.pos_of_ne_zero (fun h0 => by simp [h0] at hab)
    have hb : 1 ≤ b := Nat.pos_of_ne_zero (fun h0 => by simp [h0] at hab)
    have hcop := Nat.coprime_mul_iff_left.1 h
    have hu : ZMod.unitOfCoprime (a * b) h =
        ZMod.unitOfCoprime a hcop.1 * ZMod.unitOfCoprime b hcop.2 := by
      ext; simp
    rw [hf a b ha hb, iha ha (fun p hp hpa => hB p hp (dvd_mul_of_dvd_left hpa b)) hcop.1,
      ihb hb (fun p hp hpb => hB p hp (dvd_mul_of_dvd_right hpb a)) hcop.2, hu, map_mul,
      toAdd_mul]

/-- A linear form `a + b s` with `p ∤ b` is divisible by the prime `p` for at most `X / p + 1`
values `s < X` (the solutions form one residue class mod `p`). -/
lemma card_filter_prime_dvd_linear_le {p a b X : ℕ} (hp : p.Prime) (hb : ¬ p ∣ b) :
    ((Finset.range X).filter (fun s => p ∣ a + b * s)).card ≤ X / p + 1 := by
  have hinj : Set.InjOn (fun s => s / p) ((Finset.range X).filter (fun s => p ∣ a + b * s)) := by
    intro s hs s' hs' heq
    simp only [Finset.coe_filter, Finset.mem_range, Set.mem_ofPred_eq] at hs hs'
    have h1 : ((a + b * s : ℕ) : ZMod p) = 0 := (ZMod.natCast_eq_zero_iff _ _).2 hs.2
    have h2 : ((a + b * s' : ℕ) : ZMod p) = 0 := (ZMod.natCast_eq_zero_iff _ _).2 hs'.2
    have hb' : (b : ZMod p) ≠ 0 := fun h => hb ((ZMod.natCast_eq_zero_iff _ _).1 h)
    have := Fact.mk hp
    have hss : (s : ZMod p) = s' := by
      push_cast at h1 h2
      have : (b : ZMod p) * (s - s') = 0 := by linear_combination h1 - h2
      rcases mul_eq_zero.1 this with h | h
      · exact absurd h hb'
      · exact sub_eq_zero.1 h
    have hmod := (ZMod.natCast_eq_natCast_iff' s s' p).1 hss
    simp only at heq
    rw [← Nat.div_add_mod s p, ← Nat.div_add_mod s' p, heq, hmod]
  refine le_trans (Finset.card_le_card_of_injOn (t := Finset.range (X / p + 1)) _ ?_ hinj)
    (Finset.card_range _).le
  intro s hs
  simp only [Finset.coe_filter, Finset.mem_range, Set.mem_ofPred_eq] at hs
  simp only [Finset.coe_range, Set.mem_Iio]
  exact Nat.lt_succ_of_le (Nat.div_le_div_right hs.1.le)

/-- **Three consecutive `k`-th power residues for labelings that pretend to be an odd-order
character.**

Let `k` be odd, `Q ≥ 1`, `f : ℕ → ZMod k` completely additive on positive integers, and
`ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k)`. Let `B ⊆ ℕ` with `∑_{p ∈ B} 1/p < ∞`. If
`f p = ψ(p mod Q)` for every prime `p ∤ Q` with `p ∉ B`, then `f` vanishes at three consecutive
positive integers. -/
theorem run_of_character_labeling_off_summable {k Q : ℕ} (hk : Odd k) (hQ : 1 ≤ Q)
    (f : ℕ → ZMod k) (hf : ∀ a b : ℕ, 1 ≤ a → 1 ≤ b → f (a * b) = f a + f b)
    (ψ : (ZMod Q)ˣ →* Multiplicative (ZMod k)) (B : Set ℕ)
    (hB : Summable (fun p : B => (1 : ℝ) / p))
    (hψ : ∀ (p : ℕ) (hp : p.Prime) (hpQ : ¬ p ∣ Q), p ∉ B →
      f p = toAdd (ψ (ZMod.unitOfCoprime p ((Nat.Prime.coprime_iff_not_dvd hp).2 hpQ)))) :
    ∃ n ≥ 1, f n = 0 ∧ f (n + 1) = 0 ∧ f (n + 2) = 0 := by
  classical
  have hk0 : k ≠ 0 := by rintro rfl; exact absurd hk (by decide)
  -- Tails of `∑_{p ∈ B} 1/p` are small.
  have hgs : Summable (B.indicator (fun n : ℕ => (1 : ℝ) / n)) :=
    summable_subtype_iff_indicator.1 hB
  have htail : ∀ ε > (0 : ℝ), ∃ y : ℕ, ∀ F : Finset ℕ, (∀ p ∈ F, p ∈ B ∧ y < p) →
      ∑ p ∈ F, (1 : ℝ) / p < ε := by
    intro ε hε
    obtain ⟨S, hS⟩ := summable_iff_vanishing_norm.1 hgs ε hε
    refine ⟨S.sup id, fun F hF => ?_⟩
    have hdis : Disjoint F S := Finset.disjoint_left.2 fun p hpF hpS =>
      absurd (Finset.le_sup (f := id) hpS) (not_le.2 (hF p hpF).2)
    have h := hS F hdis
    rw [Finset.sum_congr rfl fun p hp => Set.indicator_of_mem (hF p hp).1 _,
      Real.norm_eq_abs] at h
    exact lt_of_abs_lt h
  -- First cut-off `y`, modulus `N₀`, multiplier `C`.
  obtain ⟨y0, hy0⟩ := htail (1 / 6) (by norm_num)
  set y : ℕ := y0 + 2 with hydef
  set N0 : ℕ := 2 * Q * y.factorial with hN0def
  have hN0 : 2 ≤ N0 := by
    have : 1 ≤ Q * y.factorial := Nat.one_le_iff_ne_zero.2 (by positivity)
    rw [hN0def, mul_assoc]; omega
  have hQN : Q ∣ N0 := ⟨2 * y.factorial, by rw [hN0def]; ring⟩
  have hfacN : y.factorial ∣ N0 := dvd_mul_left _ _
  set C : ℕ := N0 ^ k with hCdef
  have hC : 2 ≤ C := le_trans hN0 (Nat.le_self_pow hk0 _)
  -- Second cut-off `Z`, length `X` of the `s`-range, bound `M` for the three numbers.
  set ε2 : ℝ := 1 / (12 * ((C : ℝ) + 1) * ((N0 : ℝ) + 1)) with hε2
  obtain ⟨Z, hZ⟩ := htail ε2 (by positivity)
  set X : ℕ := 12 * (Z + 1) with hXdef
  set M : ℕ := C + 1 + C * N0 * X with hMdef
  set F : Finset ℕ := (Finset.Ioc y M).filter (fun p => p.Prime ∧ p ∈ B ∧ ¬ p ∣ N0) with hFdef
  -- Some `s < X` survives the sieve by the primes in `F`.
  obtain ⟨s, hsX, hs⟩ : ∃ s < X, ∀ p ∈ F, ¬ (p ∣ 1 + N0 * s ∨ p ∣ (C - 1) + C * N0 * s ∨
      p ∣ (C + 1) + C * N0 * s) := by
    by_contra hne
    push Not at hne
    set A : ℕ → ℕ → ℕ → Finset ℕ :=
      fun p a b => (Finset.range X).filter (fun s => p ∣ a + b * s) with hAdef
    have hsub : Finset.range X ⊆
        F.biUnion (fun p => A p 1 N0 ∪ A p (C - 1) (C * N0) ∪ A p (C + 1) (C * N0)) := by
      intro s hs
      obtain ⟨p, hpF, hp⟩ := hne s (Finset.mem_range.1 hs)
      rw [Finset.mem_biUnion]
      refine ⟨p, hpF, ?_⟩
      simp only [hAdef, Finset.mem_union, Finset.mem_filter]
      tauto
    have hcard : X ≤ ∑ p ∈ F, 3 * (X / p + 1) := by
      calc X = (Finset.range X).card := (Finset.card_range X).symm
        _ ≤ _ := Finset.card_le_card hsub
        _ ≤ ∑ p ∈ F, (A p 1 N0 ∪ A p (C - 1) (C * N0) ∪ A p (C + 1) (C * N0)).card :=
          Finset.card_biUnion_le
        _ ≤ ∑ p ∈ F, 3 * (X / p + 1) := by
          apply Finset.sum_le_sum
          intro p hp
          obtain ⟨-, hpp, -, hpN⟩ := Finset.mem_filter.1 hp
          have hbN : ¬ p ∣ C * N0 := by
            intro h
            rcases (Nat.Prime.dvd_mul hpp).1 h with h | h
            · exact hpN (hpp.dvd_of_dvd_pow h)
            · exact hpN h
          calc _ ≤ (A p 1 N0 ∪ A p (C - 1) (C * N0)).card + (A p (C + 1) (C * N0)).card :=
                Finset.card_union_le _ _
            _ ≤ (A p 1 N0).card + (A p (C - 1) (C * N0)).card + (A p (C + 1) (C * N0)).card :=
                Nat.add_le_add_right (Finset.card_union_le _ _) _
            _ ≤ (X / p + 1) + (X / p + 1) + (X / p + 1) :=
                add_le_add (add_le_add (card_filter_prime_dvd_linear_le hpp hpN)
                  (card_filter_prime_dvd_linear_le hpp hbN)) (card_filter_prime_dvd_linear_le hpp hbN)
            _ = 3 * (X / p + 1) := by ring
    have hX : (0 : ℝ) < X := by rw [hXdef]; positivity
    have hFsum : ∑ p ∈ F, (1 : ℝ) / p < 1 / 6 := hy0 F fun p hp => by
      obtain ⟨hpI, -, hpB, -⟩ := Finset.mem_filter.1 hp
      exact ⟨hpB, by have := (Finset.mem_Ioc.1 hpI).1; omega⟩
    have hFcard : (F.card : ℝ) ≤ (Z + 1) + M * ε2 := by
      rw [← Finset.card_filter_add_card_filter_not (s := F) (fun p => p ≤ Z)]
      push_cast
      gcongr ?_ + ?_
      · have : (F.filter (fun p => p ≤ Z)).card ≤ (Finset.range (Z + 1)).card :=
          Finset.card_le_card fun p hp =>
            Finset.mem_range.2 (Nat.lt_succ_of_le (Finset.mem_filter.1 hp).2)
        rw [Finset.card_range] at this
        exact_mod_cast this
      · set F2 := F.filter (fun p => ¬ p ≤ Z)
        have hF2 : ∀ p ∈ F2, p ∈ B ∧ Z < p ∧ 0 < p ∧ p ≤ M := fun p hp => by
          obtain ⟨hpF, hpZ⟩ := Finset.mem_filter.1 hp
          obtain ⟨hpI, hpp, hpB, -⟩ := Finset.mem_filter.1 hpF
          exact ⟨hpB, not_le.1 hpZ, hpp.pos, (Finset.mem_Ioc.1 hpI).2⟩
        have hsum := hZ F2 fun p hp => ⟨(hF2 p hp).1, (hF2 p hp).2.1⟩
        calc (F2.card : ℝ) = ∑ p ∈ F2, (1 : ℝ) := by simp
          _ ≤ ∑ p ∈ F2, (M : ℝ) * (1 / p) := by
            apply Finset.sum_le_sum
            intro p hp
            obtain ⟨-, -, hp0, hpM⟩ := hF2 p hp
            have hp0' : (0 : ℝ) < p := by exact_mod_cast hp0
            rw [mul_one_div, le_div_iff₀ hp0', one_mul]
            exact_mod_cast hpM
          _ = M * ∑ p ∈ F2, (1 : ℝ) / p := by rw [Finset.mul_sum]
          _ ≤ M * ε2 := by gcongr
    have hM : (M : ℝ) ≤ ((C : ℝ) + 1) * ((N0 : ℝ) + 1) * X := by
      have hX1 : (1 : ℝ) ≤ X := by
        have : 1 ≤ X := by rw [hXdef]; omega
        exact_mod_cast this
      rw [hMdef]; push_cast
      nlinarith [mul_nonneg (by positivity : (0 : ℝ) ≤ (C : ℝ) + 1) (sub_nonneg.2 hX1),
        mul_nonneg (by positivity : (0 : ℝ) ≤ N0) (by positivity : (0 : ℝ) ≤ X)]
    have hMε : (M : ℝ) * ε2 ≤ X / 12 := by
      rw [hε2, mul_one_div, div_le_div_iff₀ (by positivity) (by norm_num)]
      nlinarith [hM]
    have hreal : (X : ℝ) ≤ ∑ p ∈ F, 3 * ((X : ℝ) / p + 1) := by
      calc (X : ℝ) ≤ ((∑ p ∈ F, 3 * (X / p + 1) : ℕ) : ℝ) := by exact_mod_cast hcard
        _ = ∑ p ∈ F, 3 * (((X / p : ℕ) : ℝ) + 1) := by push_cast; rfl
        _ ≤ _ := by gcongr; exact Nat.cast_div_le
    have hexp : ∑ p ∈ F, 3 * ((X : ℝ) / p + 1) =
        3 * X * ∑ p ∈ F, (1 : ℝ) / p + 3 * F.card := by
      rw [Finset.mul_sum, Finset.card_eq_sum_ones, Nat.cast_sum, Finset.mul_sum,
        ← Finset.sum_add_distrib]
      exact Finset.sum_congr rfl fun p _ => by push_cast; ring
    have hXZ : (X : ℝ) = 12 * ((Z : ℝ) + 1) := by rw [hXdef]; push_cast; ring
    have h1 : 3 * (X : ℝ) * ∑ p ∈ F, (1 : ℝ) / p < 3 * X * (1 / 6) := by gcongr
    nlinarith
  -- The run `n = C t - 1, C t, C t + 1` with `t = 1 + N₀ s`.
  set t : ℕ := 1 + N0 * s with htdef
  set u : ℕ := (C - 1) + C * N0 * s with hudef
  have hu1 : u + 1 = C * t := by
    rw [hudef, htdef]; zify [(by omega : 1 ≤ C)]; ring
  have hCt : C * t = C + C * N0 * s := by rw [htdef]; ring
  have hv : (C + 1) + C * N0 * s = u + 2 := by have := hu1.trans hCt; linarith
  have hneg : toAdd (ψ (-1)) = 0 := by
    have h2 : toAdd (ψ (-1)) + toAdd (ψ (-1)) = 0 := by
      rw [← toAdd_mul, ← map_mul, neg_one_mul, neg_neg, map_one, toAdd_one]
    obtain ⟨m, rfl⟩ := hk
    have hcast : ((2 * m + 1 : ℕ) : ZMod (2 * m + 1)) = 0 := ZMod.natCast_self _
    push_cast at hcast
    linear_combination (toAdd (ψ (-1))) * hcast - (m : ZMod (2 * m + 1)) * h2
  have hchar := eq_char_of_good_set f hf ψ B hψ
  -- Prime factors of the three numbers are good.
  have key : ∀ m : ℕ, 1 ≤ m → m ≤ M → (∀ p : ℕ, p.Prime → p ∣ N0 → ¬ p ∣ m) →
      (∀ p ∈ F, ¬ p ∣ m) → ∀ p : ℕ, p.Prime → p ∣ m → p ∉ B := by
    intro m hm1 hmM hN hF p hp hpm hpB
    by_cases hpN : p ∣ N0
    · exact hN p hp hpN hpm
    · have hyp : y < p := by
        by_contra hle
        exact hpN ((Nat.dvd_factorial hp.pos (not_lt.1 hle)).trans hfacN)
      exact hF p (Finset.mem_filter.2 ⟨Finset.mem_Ioc.2 ⟨hyp,
        (Nat.le_of_dvd hm1 hpm).trans hmM⟩, hp, hpB, hpN⟩) hpm
  have hNs : N0 * s ≤ C * N0 * s := by
    have := Nat.mul_le_mul_right (N0 * s) (show 1 ≤ C by omega)
    rwa [one_mul, ← mul_assoc] at this
  have hsM : C * N0 * s ≤ C * N0 * X := Nat.mul_le_mul_left _ hsX.le
  have hpow : ∀ j : ℕ, f (N0 ^ j) = (j : ZMod k) * f N0 := by
    intro j
    induction j with
    | zero =>
      have := hf 1 1 le_rfl le_rfl
      simp only [mul_one] at this
      simpa using left_eq_add.mp this
    | succ j ih =>
      rw [pow_succ, hf _ _ (Nat.one_le_pow _ _ (by omega)) (by omega), ih]
      push_cast; ring
  have hfC : f C = 0 := by rw [hCdef, hpow, ZMod.natCast_self, zero_mul]
  have hN0Q : (N0 : ZMod Q) = 0 := (ZMod.natCast_eq_zero_iff _ _).2 hQN
  have hCQ : (C : ZMod Q) = 0 := (ZMod.natCast_eq_zero_iff _ _).2 (hQN.trans (dvd_pow_self _ hk0))
  have hpC : ∀ p : ℕ, p ∣ N0 → p ∣ C * t := fun p hpN =>
    dvd_mul_of_dvd_left (hpN.trans (dvd_pow_self _ hk0)) t
  have hs' := fun p hp => hs p hp
  rw [hv] at hs'
  -- t = 1 + N₀ s
  have hgt : ∀ p : ℕ, p.Prime → p ∣ t → p ∉ B := key t (by omega) (by omega)
    (fun p hp hpN hpt => hp.one_lt.ne' (Nat.dvd_one.1
      ((Nat.dvd_add_left (dvd_mul_of_dvd_left hpN s)).1 hpt)))
    (fun p hpF hpt => hs' p hpF (Or.inl hpt))
  -- u = C t - 1
  have hgu : ∀ p : ℕ, p.Prime → p ∣ u → p ∉ B := key u (by omega) (by omega)
    (fun p hp hpN hpu => hp.one_lt.ne' (Nat.dvd_one.1
      ((Nat.dvd_add_right hpu).1 (hu1 ▸ hpC p hpN))))
    (fun p hpF hpu => hs' p hpF (Or.inr (Or.inl hpu)))
  -- u + 2 = C t + 1
  have hgv : ∀ p : ℕ, p.Prime → p ∣ u + 2 → p ∉ B := key (u + 2) (by omega) (by omega)
    (fun p hp hpN hpv => hp.one_lt.ne' (Nat.dvd_one.1
      ((Nat.dvd_add_right (hpC p hpN)).1 (by rw [← hu1]; exact hpv))))
    (fun p hpF hpv => hs' p hpF (Or.inr (Or.inr hpv)))
  have hct : (t : ZMod Q) = 1 := by rw [htdef]; push_cast; rw [hN0Q]; ring
  have hcu : (u : ZMod Q) = -1 := by
    have := congrArg (Nat.cast : ℕ → ZMod Q) hu1
    push_cast at this
    rw [hCQ, zero_mul] at this
    linear_combination this
  have hcv : ((u + 2 : ℕ) : ZMod Q) = 1 := by push_cast; rw [hcu]; ring
  refine ⟨u, by omega, ?_, ?_, ?_⟩
  · have hcop : u.Coprime Q := by rw [← ZMod.isUnit_iff_coprime, hcu]; exact isUnit_one.neg
    have hU : ZMod.unitOfCoprime u hcop = -1 := by ext; simp [hcu]
    rw [hchar u (by omega) hgu hcop, hU, hneg]
  · have hcop : t.Coprime Q := by rw [← ZMod.isUnit_iff_coprime, hct]; exact isUnit_one
    have hU : ZMod.unitOfCoprime t hcop = 1 := by ext; simp [hct]
    rw [hu1, hf C t (by omega) (by omega), hfC, zero_add, hchar t (by omega) hgt hcop, hU,
      map_one, toAdd_one]
  · have hcop : (u + 2).Coprime Q := by rw [← ZMod.isUnit_iff_coprime, hcv]; exact isUnit_one
    have hU : ZMod.unitOfCoprime (u + 2) hcop = 1 := by ext; simp [hcv]
    rw [hchar (u + 2) (by omega) hgv hcop, hU, map_one, toAdd_one]

end Erdos436

#print axioms Erdos436.run_of_character_labeling_off_summable
