{-# OPTIONS --safe --cubical --guardedness #-}
-- SPDX-License-Identifier: MPL-2.0
-- Experimental candidates for B3+, B5/B6. NOT in the ordinary proof profile.
module GlueViews where

open import Agda.Primitive.Cubical using (I; i0; i1; Partial)
  renaming (primINeg to ~_; primIMax to _∨_; primIMin to _∧_;
            primTransp to transport; primHComp to hcomp)
open import Agda.Builtin.Cubical.Path using (_≡_; PathP)
open import Agda.Builtin.Cubical.Glue using (_≃_; isEquiv; equiv-proof; pathToEquiv; primGlue; prim^glue)
import Agda.Builtin.Cubical.HCompU as HC
open HC.Helpers using (isContr)
open import Agda.Builtin.Sigma using (Σ; _,_; fst; snd)
import SameWorldCubical as B

-- B3+: extend collapse to *all* points of the set quotient. We must not
-- assume access to a representative. Eliminate into a proposition twice.
Prop : Set → Set
Prop T = (x y : T) → x ≡ y

-- Fill the boundary in a proposition by contracting it to the seed.
fill : ∀ {T : Set} → Prop T → {φ : I} → Partial φ T → T → T
fill one side seed = hcomp (λ j u → one seed (side u) j) seed

module Eliminate {A : Set} {R : A → A → Set} (P : A B./ R → Set)
                 (one : ∀ x → Prop (P x)) (base : ∀ a → P B.[ a ]) where
  elim : ∀ x → P x
  elim B.[ a ] = base a
  elim (B.eq/ a b e i) = fill (one (B.eq/ a b e i))
    (λ { (i = i0) → base a ; (i = i1) → base b })
    (transport (λ k → P (B.eq/ a b e (k ∧ i))) i0 (base a))
  elim (B.squash/ x y p q j i) = fill (one (B.squash/ x y p q j i))
    (λ { (i = i0) → elim x ; (i = i1) → elim y
       ; (j = i0) → elim (p i) ; (j = i1) → elim (q i) })
    (transport (λ k → P (B.squash/ x y p q j (k ∧ i))) i0 (elim x))

module Complete {In W P : Set} (step : W → In → W) (set : B.isSet P) (p : W → P) where
  open B.Seen In W step set p

  Goal : Known → Known → Set
  Goal x y = KV._~_ x y → x ≡ y

  one : ∀ x y → Prop (Goal x y)
  one x y f g i e = B.squash/ x y (f e) (g e) i

  collapse-all : ∀ x y → Goal x y
  collapse-all = Eliminate.elim (λ x → ∀ y → Goal x y)
    (λ x f g i y → one x y (f y) (g y) i)
    (λ w → Eliminate.elim (Goal (cls w)) (one (cls w)) (collapse w))

-- B5: use univalence on the two descriptions of the B4 residue.
-- For an equivalence A ≃ B we glue A onto the 0-face of B. Giving the
-- identity on the 1-face makes both endpoints compute judgementally.
identity : (A : Set) → A ≃ A
fst (identity A) a = a
equiv-proof (snd (identity A)) a = (a , B.refl) ,
  λ { (b , p) i → p (~ i) , (λ j → p ((~ i) ∨ j)) }

ua : ∀ {X Y : Set} → X ≃ Y → X ≡ Y
ua {X} {Y} e i = primGlue Y {φ = (~ i) ∨ i}
  (λ { (i = i0) → X ; (i = i1) → Y })
  (λ { (i = i0) → e ; (i = i1) → identity Y })

along : ∀ {X Y : Set} (e : X ≃ Y) (x : X) → PathP (λ i → ua e i) x (fst e x)
along {X} {Y} e x i = prim^glue {A = Y} {φ = (~ i) ∨ i}
  {T = λ { (i = i0) → X ; (i = i1) → Y }}
  {e = λ { (i = i0) → e ; (i = i1) → identity Y }}
  (λ { (i = i0) → x ; (i = i1) → fst e x }) (fst e x)

compute : ∀ {X Y : Set} (e : X ≃ Y) (x : X) → transport (λ i → ua e i) i0 x ≡ fst e x
compute e x i = transport (λ j → ua e (i ∨ j)) i (along e x i)

-- Both inverse laws, not merely a way to manufacture a path. Agda's
-- pathToEquiv is transport equipped with a contraction of each fibre.
unpack : ∀ {X Y : Set} → X ≡ Y → X ≃ Y
unpack path = pathToEquiv (λ i → path i)

unique-centre : ∀ {T : Set} → Prop (isContr T)
fst (unique-centre (a , f) (b , g) i) = f b i
snd (unique-centre (a , f) (b , g) i) x j = hcomp
  (λ k → λ { (i = i0) → f (f x j) k ; (i = i1) → f (g x j) k
           ; (j = i0) → f (f b i) k ; (j = i1) → f x k }) a

unique-proof : ∀ {X Y : Set} (f : X → Y) → Prop (isEquiv f)
equiv-proof (unique-proof f e e′ i) y = unique-centre (equiv-proof e y) (equiv-proof e′ y) i

same-map : ∀ {X Y : Set} (e e′ : X ≃ Y) → (∀ x → fst e x ≡ fst e′ x) → e ≡ e′
fst (same-map e e′ eq i) x = eq x i
snd (same-map e e′ eq i) = fill (unique-proof (λ x → eq x i))
  (λ { (i = i0) → snd e ; (i = i1) → snd e′ })
  (transport (λ j → isEquiv (λ x → eq x (i ∧ j))) i0 (snd e))

unpack-ua : ∀ {X Y : Set} (e : X ≃ Y) → unpack (ua e) ≡ e
unpack-ua e = same-map (unpack (ua e)) e (compute e)

-- For the reverse law, contract the identity glue, then use path induction
-- by transporting along successively longer initial segments of the path.
unit : ∀ X → ua (identity X) ≡ (λ _ → X)
unit X j i = primGlue X {φ = (~ i) ∨ i ∨ j}
  (λ { (i = i0) → X ; (i = i1) → X ; (j = i1) → X })
  (λ { (i = i0) → identity X ; (i = i1) → identity X ; (j = i1) → identity X })

base-path : ∀ X → ua (unpack (λ _ → X)) ≡ (λ _ → X)
base-path X j = hcomp (λ k → λ { (j = i0) → ua (eq (~ k)) ; (j = i1) → (λ _ → X) }) (unit X j)
  where
  eq : unpack (λ _ → X) ≡ identity X
  eq = same-map (unpack (λ _ → X)) (identity X) (λ x i → transport (λ _ → X) i x)

ua-unpack : ∀ {X Y : Set} (p : X ≡ Y) → ua (unpack p) ≡ p
ua-unpack {X} p = transport (λ i → ua (unpack (λ j → p (i ∧ j))) ≡ (λ j → p (i ∧ j))) i0 (base-path X)

-- B6: gluing two spaces ONLY along an explicit span, not merging equal
-- looking values. The recursor requires a path for every shared witness.
data Join {S L R : Set} (l : S → L) (r : S → R) : Set where
  left : L → Join l r
  right : R → Join l r
  meet : (s : S) → left (l s) ≡ right (r s)

module Descent {S L R T : Set} (l : S → L) (r : S → R) where
  record Compatible : Set where
    constructor pair
    field
      a : L → T
      b : R → T
      same : (s : S) → a (l s) ≡ b (r s)
  open Compatible

  glue : Compatible → Join l r → T
  glue f (left x) = a f x
  glue f (right y) = b f y
  glue f (meet s i) = same f s i

  cut : (Join l r → T) → Compatible
  cut f = pair (λ x → f (left x)) (λ y → f (right y)) (λ s i → f (meet s i))

  cut-glue : ∀ f → cut (glue f) ≡ f
  cut-glue f = B.refl

  glue-cut : ∀ f → glue (cut f) ≡ f
  glue-cut f i (left x) = f (left x)
  glue-cut f i (right y) = f (right y)
  glue-cut f i (meet s j) = f (meet s j)

module Residue {In W P Q : Set} (step : W → In → W)
               (p : W → P) (q : W → Q) (w : W) where
  module M = B.World In W step
  module L = M.View p
  module R = M.View q
  module J = B.Two In W step p q

  Fibre = J.SameWorld (L.beh w) (R.beh w)
  -- The two maps of B4 are strict inverses. Contract each fibre by
  -- following the given path backwards, contracting its remaining tail.
  equiv : Fibre ≃ J.Hidden w
  fst equiv = J.to
  equiv-proof (snd equiv) y = (J.from y , B.refl) ,
    λ { (x , path) i → J.from (path (~ i)) , (λ j → path ((~ i) ∨ j)) }

  identify : Fibre ≡ J.Hidden w
  identify = ua equiv

  read-back : ∀ x → transport (λ i → identify i) i0 x ≡ J.to x
  read-back = compute equiv

  -- Distinct from the fibre: the pushout lets a consumer of EITHER
  -- observer's compatible states descend when it agrees on their overlap.
  forget-right : J.Hidden w → Σ W (λ v → L._~_ v w)
  forget-right (v , lp , rp) = v , lp
  forget-left : J.Hidden w → Σ W (λ v → R._~_ v w)
  forget-left (v , lp , rp) = v , rp

  Combined = Join forget-right forget-left
  module Consumer (T : Set) = Descent {T = T} forget-right forget-left
