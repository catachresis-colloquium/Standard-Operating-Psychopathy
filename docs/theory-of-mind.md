# What this repository claims about other minds

**A note for conversations with psychologists.** It is not a literature
review and it is not a claim of a better theory of mind. It states what is
checked here, what the nearest formal literature actually establishes, and
which of three unrelated things "compresence" could mean. Every claim below
is either a file in this repository or a citation someone else owns.

Short version: **there is no theory-of-mind model in this repository.** There
is a checked statement about *what a seat may observe*. That is a different
question, and it is the one formal ToM mostly leaves open.

## 1. What is actually here

No agent in this codebase infers another agent's belief. `ask` answers "did
Len look for himself?" about the pair of reports *this resident heard*; it is
not "what does Dennis think Margaret thinks". The ward residents are not
autonomous; Jean and Len react to notes.

What is checked, in [pantry](../verification/pantry), for a small
conversation model that starts *after* two lines have been heard:

| Claim | File |
| --- | --- |
| A page is not enough to continue: four private situations behind one page | `Resume.separate-four` |
| A page **plus two bits** suffices for every future sequence, and is least for that purpose in the relative-information preorder | `Resume.sufficient`, `Resume.least`, `Resume.adequate` |
| Retelling and borrowing never manufacture a new sighting | `Pantry.no-new-sighting` |
| Two honest voices do not imply two independent sightings | `Pantry.two?`, `Recovery.no-counter` |
| An event vocabulary reconstructs the recipient's state, not the world | `Disclosure.limited`, `Disclosure.fresh` |
| Substantially more information does not buy a privacy guarantee | `UseFloors` |
| Swapping and piling as design choices, and the tempting gauge | `Compresence` |

The shape of this is **information flow and observational equivalence**, not
belief ascription. `SameWorld` / `Umwelt` put one physical history behind two
projections with a shared readout. That is the same shape as noninterference
and declassification in the security literature, and as distributed knowledge
in epistemic logic. The unusual step is that the *observer's channel* is
proved about, rather than assumed away.

## 2. What the nearest formal work establishes

**Dynamic epistemic logic for ToM.** Sally–Anne is an instance of pointed
model checking; the general belief-update problem is PSPACE-complete, and —
germane here — the *order* of reasoning is **not** the source of the
intractability. The difficulty is in the model-checking problem, not in
nested belief as such.

**Minimal ToM / registrations.** A registration is a relation between an
agent, an object and a place — not a propositional attitude — and it can be
true or false. It has signature limits: it cannot represent identity
mistakes or beliefs about mental states. This is the closest published
relative of the `Ticket × Place × Person` machinery in `Pantry`, and it is
the honest bridge to make.

**Simplicial models of distributed knowledge.** Global states are facets of a
chromatic simplicial complex; a vertex is one agent's local view; two facets
sharing the *a*-coloured vertex are indistinguishable for *a*; sharing *k*
vertices means *k* agents cannot tell two states apart. This is the natural
formalism for "who is genuinely in the same situation", and it is the
technical route I would take for the compresence reading in §4.

**Bayesian ToM / inverse planning.** The deliverable is a *graded* posterior
over goals and beliefs, fitted to human judgements on lab tasks. This
repository has no graded credence, no likelihood model, no recursion depth
and no human-subject fit. Those are absent by design, not by oversight.

**LLM ToM evaluations.** The live methodological argument there is
behaviour-matching versus computation-matching, and the recurring finding
that small perturbations to a task can destroy performance while
structurally identical variants pass. The `leak-control` check in
[`check.sh`](../verification/check.sh) — an altered seat cursor must fail a
paired-bytes assertion — is exactly the kind of negative control that
literature keeps asking for.

## 3. What may and may not be said

| May be said | May not be said |
| --- | --- |
| A machine-checked counterexample to a plausible player projection exists, and the observation rule that avoids it is written down | "This is a theory of mind" |
| For one small model, a compact sufficient state is characterised in both directions | "This scales, or is efficient" |
| Two honest reports are not two independent sources, proved for a model | "We model testimony" generally |
| Formal ToM usually fixes the observer's access and varies the agent's belief; here the access is the object of proof | "Better than dynamic epistemic logic" |
| The Rust implementation is tested against paired histories, including a negative control | "The Rust refines the Agda" — there is no such proof |

The defensible one-sentence claim is narrow: *most formal treatments of other
minds prove things about the content of a belief while assuming the
observer's channel; this proves things about the channel, for a model small
enough to check.* Whether that is worth more than a formal ToM depends on the
question being asked, and it is not the same question.

## 4. "Compresence" — three unrelated meanings

The word is badly overloaded. Which one is meant changes the next experiment
completely, so it is worth asking.

**(a) Trope-theoretic compresence.** Objects are bundles of *compresent*
tropes; a trope is a particular instance of a property, and "compresent" means
"in the same place". This reading has the most to do with this repository,
because `docs/reuse.md` already proposes the pantry histories as **swapping**
and **piling** cases — Armstrong's two standing objections to bundles of
tropes. [`Compresence.agda`](../verification/pantry/Compresence.agda) now
takes them seriously:

- **Swapping.** Two exactly resembling tropes exchange bundles. The author's
  provenance records a real difference (`swap-is-real`). The listener cannot
  see it under the sealed retelling/borrowing actions of `Pantry.Input`
  (`swap-blind`). Reading out the original witness **instead** of the speaker
  would expose the swap even at the opening (`unmask-not-blind`).
- **Piling.** A retelling adds no particular, so the author's own roots agree
  (`piling-empty`). This is empty in the strongest available sense; the local
  `Minting` module is what an anti-piling rule would have to forbid, and it is
  precisely the mutant the gate already rejects.
- **Sharing versus distinct sightings.** In `copied` and `checked`, asking
  whether the second speaker looked for himself separates the histories.
  It cannot count sightings generally. Two readers of different notes can
  give the same answer as two readers of one (`Recovery.still-no-counter`).
  See [the matched runs](ultraplan.md#one-more-question-for-the-author).
- **The tempting gauge.** Relay depth is computed from the host's report
  trees, **not** the page. An extra retelling can leave the page unchanged
  (`piling-silent`) but raise the gauge (`gauge-loud`). Even this extra
  information cannot count sightings (`gauge-blind`, `blind-to-roots`).

Cost of taking this route: trope theory's own open problems (how tropes are
individuated, whether piling should be excluded at all, the compresence
regress) become this project's open problems. Note also that "a swap is
undetectable, so it is not a real difference" is itself a noninterference
claim — the metaphysics would be formalised in machinery this repository
already owns. That is fine, provided it is said out loud.

**(b) Phenomenological compresence.** Co-presence, the second-person,
intercorporeality, we-intentionality; social understanding as direct
perception in a shared situation rather than inference over hidden states.
Closer to the architecture than it looks: `Shared { phase, open, cups, tea }`
versus `Cognition { room, pocket, recall, search, read, voices, answer }` in
[`view.rs`](../crates/sop-ward/src/view.rs), and `Umwelt.Shared.agreement`,
*are* one co-present readout with two private perspectives. If this is the
intended reading, the technical target is the simplicial model in §2 —
"compresent" becoming "shares a facet", with distributed knowledge available
for free.

**(c) Zajonc's mere compresence.** In social psychology this usually means
*mere presence of others* raising drive: facilitation on easy tasks,
interference on hard ones, even with a blindfolded observer in earplugs. If a
psychologist said the word casually, this may be what was meant, and it points
at tone and `Affect`, not at belief at all. Worth ruling out before building
on it.

## 5. Cheapest honest next steps

1. Ask which of §4(a)–(c) was meant.
2. The three matched histories in [entry 02](design-journal.md#2026-12-12--02--the-key-was-there)
   are already the swapping and piling fixtures; `Compresence` is the first
   instalment, not the last. Next is a *use* fixture in the trope checker, per
   [hand-offs](hand-offs.md#4-trope-checker-and-particularity-workbench).
3. The apprentice/specialist relationship in the [design journal](design-journal.md)
   distinguishes recognition, execution, consent and joint ability. That is
   where a we-intentionality reading would have to earn its place, and where
   the game stops being a two-seat conversation.
4. Keep `leak-verdict: unverified` and "no nested belief model" visible
   wherever the comparison is made. The comparison only survives while the
   claim stays this narrow.
