{-# OPTIONS --safe --without-K --cubical-compatible #-}
-- SPDX-License-Identifier: MPL-2.0
-- What must a HOST remember to answer any future sequence of questions?
-- Not a client payload and not a minimum save for the entire Rust game.
module Resume where

open import Agda.Builtin.Equality using (_≡_; refl)
open import Agda.Builtin.Bool using (Bool; true; false)
open import Agda.Builtin.List using (List; []; _∷_)
open import Agda.Builtin.Maybe using (Maybe; nothing; just)
open import Agda.Builtin.Sigma using (_,_; fst; snd)
open import Agda.Builtin.Unit using (⊤; tt)
open import EpistemicTypes.EchoBridge
  using (Retention; Migration; Impossible; collisionForbidsMigration)
open import EpistemicTypes.ResidueSufficiency
  using (RelativeReduction; migrateWithMoreResidue)
open import SameWorld using (_×_; sym; trans)
open import Umwelt using (cong)
open import Pantry
open import Disclosure
open import TwoSeats using (strip; module H)
open import Recovery using (second-note)

Bits = Bool × Bool
bits : Scene → Bits
bits s = snd (strip s)

save : {S : Set} → (Scene → S) → Retention Scene Page S
Retention.observe (save extra) = page
Retention.retain (save extra) = extra
Retention.Cert (save extra) _ _ = ⊤
Retention.sound (save extra) _ = tt

future : List Action → Scene → Page
future xs s = page (R.Source.run s xs)

-- Pointwise, so no extensionality principle is needed. The decoder must
-- work on the whole alphabet, not just on the one replay we have on file.
Resumes : {S : Set} → (Scene → S) → Set
Resumes extra = (xs : List Action) → Migration (save extra) (future xs)

sufficient : Resumes bits
Migration.migrate (sufficient xs) p b = fst (H.Model.run (p , b) xs)
Migration.adequate (sufficient xs) s = sym (cong fst (H.replay s xs))

-- Any such decoder also answers the two one-letter experiments. Decode
-- only valid observations; the default is unreachable on generated inputs.
read-bit : Maybe Bool → Bool
read-bit nothing = false
read-bit (just b) = b

least : ∀ {S} {extra : Scene → S} → Resumes extra → RelativeReduction page bits extra
RelativeReduction.reduce (least works) p r =
  read-bit (fst (snd (Migration.migrate (works (check ∷ [])) p r))) ,
  read-bit (snd (snd (Migration.migrate (works (ask ∷ [])) p r)))
RelativeReduction.realizes (least works) s
  rewrite Migration.adequate (works (check ∷ [])) s
        | Migration.adequate (works (ask ∷ [])) s = refl

-- Converse: this is a criterion, not just a lower bound.
adequate : ∀ {S} {extra : Scene → S} → RelativeReduction page bits extra → Resumes extra
adequate {extra = extra} red xs = migrateWithMoreResidue {C = save bits} extra red (sufficient xs)

-- A3, now with an explicit test for its greatest bisimulation. Two
-- scenes give the same page on every continuation iff strip is equal.
-- This is equality on the image, not a claim that every Compact is reachable.
module P = R.Source.View page

same-strip : ∀ {s t} → strip s ≡ strip t → P._~_ s t
same-strip {s} {t} eq xs = trans (cong fst (H.replay s xs))
  (trans (cong (λ c → fst (H.Model.run c xs)) eq) (sym (cong fst (H.replay t xs))))

pair-eq : ∀ {A B : Set} {x y : A} {u v : B} → x ≡ y → u ≡ v → (x , u) ≡ (y , v)
pair-eq refl refl = refl

complete : ∀ {s t} → P._~_ s t → strip s ≡ strip t
complete eq = pair-eq (eq []) (pair-eq
  (cong (λ p → read-bit (fst (snd p))) (eq (check ∷ [])))
  (cong (λ p → read-bit (snd (snd p))) (eq (ask ∷ []))))

-- All four possibilities already occur behind ONE unasked, unchecked
-- page: copied/checked, before/after a borrow. A sufficient extra field
-- has to separate them even in this single fibre.
variant : Bits → Scene
variant (here , false) = initial (fst copied , here)
variant (here , true) = initial (fst checked , here)

one-page : ∀ b → page (variant b) ≡ page (initial copied)
one-page (_ , false) = refl
one-page (_ , true) = refl

real : ∀ b → bits (variant b) ≡ b
real (_ , false) = refl
real (_ , true) = refl

separate-four : ∀ {S} {extra : Scene → S} → Resumes extra →
                ∀ x y → extra (variant x) ≡ extra (variant y) → x ≡ y
separate-four {extra = extra} works x y eq = trans (sym (recover x)) (trans (cong read eq) (recover y))
  where
  open RelativeReduction (least {extra = extra} works)
  read = reduce (page (initial copied))
  recover : ∀ b → read (extra (variant b)) ≡ b
  recover b = trans (cong (λ p → reduce p (extra (variant b))) (sym (one-page b)))
                    (trans (realizes (variant b)) (real b))

-- Enough for every future page, yet inadequate to reconstruct history.
-- Add an audit query to the alphabet and the sufficiency claim must change.
not-an-archive : Migration (save bits) (λ s → two? (roots (fst s))) → Impossible
not-an-archive = collisionForbidsMigration (save bits) (λ s → two? (roots (fst s)))
  (initial copied) (initial second-note) refl refl (λ ())
