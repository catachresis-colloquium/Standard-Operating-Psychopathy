{-# OPTIONS --safe --without-K --cubical-compatible #-}
-- SPDX-License-Identifier: MPL-2.0
-- Uses the actual epistemic-types query judgement, not a local lookalike.
module Recovery where

open import Agda.Builtin.Bool using (Bool; false; true)
open import Agda.Builtin.Equality using (_≡_; refl)
open import Agda.Builtin.List using (List; [])
open import Agda.Builtin.Maybe using (just)
open import Agda.Builtin.Sigma using (Σ; _,_; fst; snd)
open import Agda.Builtin.Unit using (⊤; tt)
open import EpistemicTypes.EchoBridge using (Retention; Migration; Impossible)
open import EpistemicTypes.QueryRecovery using (QueryRecovery; queryConstant; migrationToQuery)
open import EpistemicTypes.ObserverSafety using (ObservationNI; transparentNIForcesQueryAgreement)
open import EpistemicTypes.ResidueSufficiency
  using (RelativeReduction; replaceResidue; queryResidueAdequate; queryResidueLeast)
open import Pantry
open import Umwelt using (cong)

-- No extra residue in the client. The certificate is compatibility with
-- *some* history, not the assertion that we possess its actual origin.
public-pair : List Input → Retention Ward View ⊤
Retention.observe (public-pair xs) w = Listener.beh w xs
Retention.retain (public-pair xs) w = tt
Retention.Cert (public-pair xs) _ v = Σ Ward (λ w → Listener.beh w xs ≡ v)
Retention.sound (public-pair xs) w = w , refl

-- One question has an adequate answer: what place did voice 2 name?
lead : ∀ xs → QueryRecovery (public-pair xs) (λ w → snd (snd (Listener.beh w xs)))
QueryRecovery.answer (lead xs) v _ = just (snd (snd v))
QueryRecovery.adequate (lead xs) w = refl

-- The same retained data cannot always answer how many sightings there
-- were, even allowing the query to return nothing on off-image inputs.
no-counter : ∀ xs → QueryRecovery (public-pair xs) (λ w → two? (roots w)) → Impossible
no-counter xs answer = clash (queryConstant answer {copied} {checked}
  (cong (λ v → v , tt) (same-to-listener xs)))
  where
  clash : two? (roots copied) ≡ two? (roots checked) → Impossible
  clash ()

-- A report is likewise no test of current presence after a hidden move.
no-freshness : QueryRecovery (public-pair []) look → Impossible
no-freshness answer = clash (queryConstant answer {copied} {step copied borrow} refl)
  where
  clash : look copied ≡ look (step copied borrow) → Impossible
  clash ()

-- Change the retained pair deliberately, *after* asking. This bit is
-- sufficient, and factors through any sufficient residue for a total
-- migration of this query. "Least" in this preorder, not in bytes.
answered : Retention Ward View Bool
answered = replaceResidue (public-pair []) ask-second

answerable : QueryRecovery answered ask-second
answerable = migrationToQuery (queryResidueAdequate (public-pair []) ask-second)

least : ∀ {S} {extra : Ward → S} → Migration (replaceResidue (public-pair []) extra) ask-second →
        RelativeReduction see ask-second extra
least {extra = extra} = queryResidueLeast {C = replaceResidue (public-pair []) extra}

not-silent : ObservationNI answerable (λ b → b) _≈_ → Impossible
not-silent ni with transparentNIForcesQueryAgreement answerable _≈_ (λ {x} {z} → ni {x} {z}) {copied} {checked} refl
... | ()

-- Len can also relay a DIFFERENT note from a later Margaret inspection.
-- Same place, same voices, same truthful "I read it", different roots.
second-note : Ward
second-note = (relay jean note , relay len (direct (saw tin margaret false second))) , true

still-no-counter : QueryRecovery answered (λ w → two? (roots w)) → Impossible
still-no-counter counter with queryConstant counter {copied} {second-note} refl
... | ()
