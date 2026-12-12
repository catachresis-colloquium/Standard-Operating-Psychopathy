{-# OPTIONS --safe --without-K --cubical-compatible #-}
-- SPDX-License-Identifier: MPL-2.0
-- Tropes, not beliefs. A *trope* is one particular sighting; its thisness
-- is its ticket. A *bundle* is one person's testimony, and its tropes are
-- the sightings compresent in it. A seat may observe a trope's resemblance
-- class and who is speaking, never the particular.
--
-- Two of Armstrong's objections are read here as design questions. Each
-- gets an answer, and each answer is refuted *in this file* if flipped —
-- so neither claim is vacuous. (The ordinary gate's `Unmask` and
-- `TicketSwap` controls are the same two flips, made in Pantry, where
-- they break Pantry's own theorems before reaching here.)
--
--   swapping — two exactly resembling tropes exchange bundles. A real
--              difference in provenance, no difference to either seat.
--              Answer: keep the particular for the author, withhold it
--              from every release. Do not deny the exchange happened.
--   piling   — a bundle gains another trope of the same kind, because
--              someone says it again. Empty in Armstrong's strongest
--              sense: the author's own roots cannot tell either. Answer:
--              nothing needs forbidding, and nothing sensibly could be.
--
-- The third case is the one the pantry needs and neither label covers:
-- two bundles may hold one shared trope or two distinct ones. Invisible
-- on the page, audible to exactly one named question.
--
-- A small ontology fixture for the pantry, not the ward.
module Compresence where

open import Agda.Builtin.Bool using (Bool; true; false)
open import Agda.Builtin.Equality using (_≡_; refl)
open import Agda.Builtin.List using (List; []; _∷_)
open import Agda.Builtin.Nat using (Nat; suc; _+_)
open import Agda.Builtin.Sigma using (_,_; fst; snd)
open import SameWorld using (_×_; ⊥; sym; trans)
open import Umwelt using (cong)
open import Pantry

is-first : Ticket → Bool
is-first first = true
is-first second = false

true≠false : true ≡ false → ⊥
true≠false ()

------------------------------------------------------------------------
-- 1. Swapping. Jean speaks first and Len second in both worlds. What
-- moves is which particular each of them is repeating.

of-margaret of-len : Impression
of-margaret = saw tin margaret true first
of-len = saw tin len false second

ordered swapped : Ward
ordered = (relay jean (direct of-margaret) , relay len (direct of-len)) , true
swapped = (relay jean (direct of-len) , relay len (direct of-margaret)) , true

-- THE choice. `hear` reads the speaker and the place; `View` holds
-- neither the ticket nor the witness. Two *exactly resembling* tropes, in
-- different bundles, therefore produce the same percept.
same-view : see ordered ≡ see swapped
same-view = refl

-- Local refutation of the alternative percept. If `View` reported the
-- *witness* of each report (the gate's `Unmask` choice), the swap would
-- be visible and the claim above would be false.
-- Note the *same type*: `Pantry.View` is `Line × Line` and `Line` is
-- `Person × Place`. So the alternative is not a change of payload, it is
-- a change of one function. `see-at-witness` is a perfectly well-typed
-- percept, and it is the one the gate's `Unmask` mutant implies.
see-at-witness : Ward → View
see-at-witness ((a , b) , _) = hear-at-witness a , hear-at-witness b
  where
  hear-at-witness : Report → Person × Place
  hear-at-witness r = witness (source r) , place (source r)

is-margaret : Person → Bool
is-margaret margaret = true
is-margaret _ = false

witness-sees-swap : see-at-witness ordered ≡ see-at-witness swapped → ⊥
witness-sees-swap eq =
  true≠false (cong (λ p → is-margaret (fst (fst p))) eq)

-- The exchange is still a real difference for the author: provenance
-- says which particular went where.
swap-is-real : roots ordered ≡ roots swapped → ⊥
swap-is-real eq = true≠false (cong (λ r → is-first (fst r)) eq)

-- The percept that would detect the swap is the ticket. Sending it to a
-- seat would answer a question nobody asked, and would turn provenance
-- into a cursor. Contrast with `same-view`, ten lines up.
ticketed : Ward → View × Ticket × Ticket
ticketed w = see w , roots w

ticketed-sees-swap : ticketed ordered ≡ ticketed swapped → ⊥
ticketed-sees-swap eq = swap-is-real (cong snd eq)

-- No permitted observation separates the two at any future word: not
-- another retelling, not a question, not a look.
swap-blind : Listener._~_ ordered swapped
swap-blind = Listener.greatest bisim same-view

swap-all-futures : ∀ {P : Set} (f : View → P) → ∀ xs →
  f (Listener.beh ordered xs) ≡ f (Listener.beh swapped xs)
swap-all-futures f xs = cong f (swap-blind xs)

-- The bridge from that to the claim it guards. A bisimulation for the
-- witness percept would have to start from an equal percept, and the
-- previous line says there is none. So `same-view` is doing real work:
-- it is the design decision, not a definitional triviality.
module _ where
  open SameWorld using (module World)
  open World Input Ward step
  open View see-at-witness using () renaming (beh to beh-at-witness)
  unmask-not-blind : ∀ (blind : (is : List Input) → beh-at-witness ordered is ≡ beh-at-witness swapped is) → ⊥
  unmask-not-blind blind = witness-sees-swap (blind [])

------------------------------------------------------------------------
-- 2. Piling. Jean says the same thing twice. Trope theory counts no new
-- particular; a belief model is tempted to count a new voice.

once piled : Ward
once = (relay jean note , relay len note) , true
piled = (relay jean (relay jean note) , relay len note) , true

-- Empty in the strongest available sense: even the author cannot tell.
piling-empty : roots piled ≡ roots once
piling-empty = no-new-sighting once (left jean ∷ [])

piling-silent : see piled ≡ see once
piling-silent = refl

piling-unasked : ask-second piled ≡ ask-second once
piling-unasked = refl

-- THE other choice, and a local refutation of it. If a retelling minted
-- a fresh particular -- the gate's `TicketSwap` mutant, which cannot
-- typecheck Pantry's own `no-new-sighting` -- then piling would *not* be
-- empty and an anti-piling rule would have something to forbid. Defined
-- here rather than by patching Pantry, so the refutation lands on this
-- file's claim instead of on a dependency's.
module Minting where
  source′ : Report → Impression
  source′ (direct i) = i
  source′ (relay _ r) = saw (place (source′ r)) (witness (source′ r)) (earlier (source′ r)) second

  roots′ : Ward → Ticket × Ticket
  roots′ ((a , b) , _) = ticket (source′ a) , ticket (source′ b)

  -- Retelling a *first-hand* report. Under `roots` these roots are equal;
  -- under `roots′` the relay has minted a fresh particular and they are
  -- not. So this is the retelling that distinguishes minting from not.
  told : Ward
  told = (direct of-margaret , relay len note) , true
  retold : Ward
  retold = (relay jean (relay jean (direct of-margaret)) , relay len note) , true

  piling-not-empty-under-minting : roots′ retold ≡ roots′ told → ⊥
  piling-not-empty-under-minting eq =
    true≠false (sym (cong (λ r → is-first (fst r)) eq))

-- ...and the same retelling is empty under the real `roots`, which is the
-- whole point of piling. Contrast with the line above.
piling-empty-retold : roots Minting.retold ≡ roots Minting.told
piling-empty-retold = no-new-sighting Minting.told (left jean ∷ [])

-- The property that makes piling empty, stated directly: no input ever
-- mints a fresh particular for the first voice.
first-ticket-stable : ∀ w i → fst (roots (step w i)) ≡ fst (roots w)
first-ticket-stable w (left p) = refl
first-ticket-stable w (right p) = refl
first-ticket-stable w borrow = refl

first-ticket-stable-all : ∀ w xs → fst (roots (M.run w xs)) ≡ fst (roots w)
first-ticket-stable-all w [] = refl
first-ticket-stable-all w (i ∷ xs) =
  trans (first-ticket-stable-all (step w i) xs) (first-ticket-stable w i)

------------------------------------------------------------------------
-- 3. Sharing versus distinctness. Not swapping (no exchange; both
-- bundles ordinary) and not piling (two genuinely distinct tropes). The
-- difference is which particular, and it is this game's central case.

shared distinct : Ward
shared = copied
distinct = checked

-- Inaudible on the page, at the opening and after any word.
sharing-blind : Listener._~_ shared distinct
sharing-blind = same-to-listener

-- Audible to exactly one question, and to the author.
sharing-heard-on-ask : ask-second shared ≡ ask-second distinct → ⊥
sharing-heard-on-ask = release

-- Hence no confidence score computed from the page can reward the
-- distinct pair over the shared one. "Do not add a confidence bonus for
-- counting voices" is a corollary here, not a style note.
no-confidence-bonus : ∀ (conf : View → Nat) → ∀ xs →
  conf (Listener.beh shared xs) ≡ conf (Listener.beh distinct xs)
no-confidence-bonus conf xs = cong conf (sharing-blind xs)

------------------------------------------------------------------------
-- 4. The tempting gauge, and why it is the wrong invariant. It is a real
-- function of the page, it is honest, and it fails in both directions.

-- The obvious gauge is not "how many voices" (always two) and not "which
-- speaker" (both say tin). It is how much assertion stands behind the
-- words: relay depth. That is what a trust meter would actually read off
-- the page, and it is honest -- it is a real function of `View`.
depth : Report → Nat
depth (direct _) = 0
depth (relay _ r) = suc (depth r)

gauge : Ward → Nat
gauge w = depth (fst (fst w)) + depth (snd (fst w))

-- First failure: it cannot recover the number of sightings. Two worlds
-- with identical gauge and different roots. Both are told once; in the first, voice 2 is a first-hand sighting by Margaret, and
-- in the second it is a first-hand sighting by Len. One trope or two.
one-trope two-tropes : Ward
one-trope = (relay jean note , direct of-margaret) , true
two-tropes = (relay jean note , direct of-len) , true

gauge-blind : gauge one-trope ≡ gauge two-tropes
gauge-blind = refl

count : Ward → Bool
count w = two? (roots w)

count-one : count one-trope ≡ false
count-one = refl

count-two : count two-tropes ≡ true
count-two = refl

blind-to-roots : count one-trope ≡ count two-tropes → ⊥
blind-to-roots ()

-- Second failure: it rises on a retelling that mints nothing, so it pays for an
-- empty possibility. A gauge that is blind to one difference and loud on
-- a non-difference cannot be trusted in either direction.
gauge-loud : gauge piled ≡ gauge once → ⊥
gauge-loud ()

-- Hence the design-journal rule is not fastidiousness. No score computed
-- from the page can be a confidence in the number of sightings. What does
-- the work is one question with a yes/no answer (`ask-second`), and it is
-- answerable only because a retelling mints nothing.
