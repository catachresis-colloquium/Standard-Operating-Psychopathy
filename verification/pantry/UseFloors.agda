{-# OPTIONS --safe --without-K --cubical-compatible #-}
-- SPDX-License-Identifier: MPL-2.0
-- Concrete separation of use sufficiency and observer privacy (not a
-- general solution to O6). The lowering below is stipulated, not inferred.
module UseFloors where

open import Agda.Builtin.Equality using (_≡_; refl)
open import Agda.Builtin.List using ([])
open import Data.Product.Base using (_,_)
open import TB.Grade using (Grade; mkGrade; present; dropped; withheld; single; ε)
open import TB.Honest using (Honest; ε-honest)
open import TB.Order using (_⊑_)
open import TB.OrderLaws using (⊑-trans)
open import SameWorld using (⊥; _×_)
open import Pantry

data Channel : Set where hint archive : Channel
Payload : Channel → Set
Payload hint = Line
Payload archive = Person × Impression

-- The speaker stays public. Only the archival channel sends the original
-- witness, observation context and ticket along with the named place.
project : (c : Channel) → Report → Payload c
project hint r = hear r
project archive r = speaker r , source r

readout : (c : Channel) → Ward → Payload c × Payload c
readout c ((a , b) , _) = project c a , project c b

grade : Channel → Grade
grade hint = mkGrade present dropped dropped dropped withheld single
grade archive = ε

both-honest : ∀ c → Honest (grade c)
both-honest hint = (λ ()) , (λ ()) , (λ ()) , (λ ()) , (λ ()) , (λ ())
both-honest archive = ε-honest

Private : Channel → Set
Private c = ∀ {w v} → w ≈ v → ∀ xs → readout c (M.run w xs) ≡ readout c (M.run v xs)

private-hint : Private hint
private-hint {w} {v} eq = Listener.greatest bisim {w} {v} eq

not-private-archive : Private archive → ⊥
not-private-archive claim = different (claim {copied} {checked} refl [])
  where
  different : readout archive copied ≡ readout archive checked → ⊥
  different ()

-- Declared full-grade floors, not a claim of real-world veracity.
searchFloor attributionFloor : Grade
searchFloor = mkGrade present dropped dropped dropped withheld single
attributionFloor = ε

usable-hint : searchFloor ⊑ grade hint
usable-hint = refl
unattributable-hint : attributionFloor ⊑ grade hint → ⊥
unattributable-hint ()

-- Every lower bound met by the hint is also met by the leaky archive.
archive-also-passes : ∀ f → f ⊑ grade hint → f ⊑ grade archive
archive-also-passes f ok = ⊑-trans f (grade hint) (grade archive) ok refl

no-sufficient-floor-for-privacy : ∀ f → f ⊑ grade hint →
  (∀ c → f ⊑ grade c → Private c) → ⊥
no-sufficient-floor-for-privacy f ok safe? =
  not-private-archive (safe? archive (archive-also-passes f ok))
