= The release rule

// SPDX-License-Identifier: CC-BY-SA-4.0

[.lead]
One rule, written once, that every consumer of a seat's page must answer to.
This is a **specification**, not an implementation. Nothing here is executable,
and no claim in it is proved; §7 says exactly what evidence exists today and
what does not.

It exists because the rule is currently implemented **four times, in four
languages**, and four copies of one rule will disagree:

[cols="2,2,3",options="header"]
|===
| Consumer | Where | What it computes

| Rust console
| link:../crates/sop-ward/src/lib.rs[lib.rs] `Session::view`, `main.rs` `render`
| which fields a page carries, and the exact bytes drawn from them

| Agda pantry
| `TwoSeats.agda`, `Disclosure.agda`, `Compresence.agda`, `UseFloors.agda`
| what a model of that page can and cannot distinguish, for a *smaller*
  machine than Rust's

| Rust pixel demo
| link:../tools/ward4.html[ward4.html] `lightAt(cell, seat)`
| which cells are lit enough to be drawn at all, as fog

| Sektor 4 prototype
| link:../sektor4/[sektor4/]
| nothing yet — it has no notion of a seat. Named here so the list is complete
  and the gap is visible.
|===

The Rust console is the closest thing to a reference, but it is **not** the
rule. It is one implementation of the rule plus a presentation choice.

== 1. What the rule governs

A **host** holds a world `W` and a request log. Two things are derived from
them:

- a **page** `P(w, s)` for seat `s`: the structured payload that seat may
  observe (today `View`);
- a **frame** `F(w, s)`: the bytes a client's console or canvas actually draws
  (today `render(&View)`; tomorrow a pixel frame).

The rule constrains `P` and `F`. It says nothing about `W`. `W` may contain
anything; the host is trusted and the world is not shared.

== 2. Three words, used strictly

These are the words the rest of the repository leans on, and they have been
loosened in prose before. Here they are pinned.

**Observed.** A value is observed by seat `s` if it appears in `P(w, s)` or in
`F(w, s)`, *or* if its presence/absence, size, timing, ordering or formatting
varies with it. A greyed-out button is observed. A blank region where a name
would be is observed. A frame that takes longer to draw is observed.

**Private to `s`.** Held in `W` and observed by `s` alone, and not observed by
any other seat. Private is a property of a *field relative to a seat*, never of
a field absolutely. `pocket` is private to its holder; `recall` is private to
whoever remembers; `last_read` and `voices` are private to the reader.

**Released.** Observed by every seat, identically. `phase`, `open`, `cups`,
`tea`. Released values may be shared only if they are *genuinely* common: a
released field that varies with a private one is a leak wearing the word
"released".

== 3. The rule

> **R1 (release).** If `w` and `w′` present the same released values to `s`,
> then they must present the same page `P(w, s) = P(w′, s)`, and the same
> frame `F(w, s) = F(w′, s)`, **except** where the difference lies in a value
> private to `s`.

> **R2 (no inference).** If `w` and `w′` differ only in values private to
> other seats, then `P(w, s) = P(w′, s)` and `F(w, s) = F(w′, s)` — including
> `next` (the sequencing cursor), the offered actions, the affect line, the
> absence of any element, and the time or size of the frame.

> **R3 (no unwitnessed difference).** R2 holds not only at the initial frame
> but across every prefix of requests. A difference that appears at request
> 40 must be derivable from something `s` witnessed in requests 1–40, or it is
> forbidden.

> **R4 (disclosure is an action).** A private value may become released, or
> become private to a different seat, **only** by an action and only by the
> action's stated effect. `ask` discloses whether the second voice was
> first-hand; it does not disclose the sighting count. `read` discloses a
> finding; it does not disclose who supplied the words.

> **R5 (projection preserves the rule).** If `F` is derived from `P` by any
> projection — a terminal renderer, a canvas, a fog function, a camera — then
> `F` satisfies R1–R3 whenever `P` does. A projection may *lose* information.
> It may never *add* a channel: not an animation, not a delay, not a sprite
> that turns toward a drawer, not a light that brightens when someone moves.

== 4. What the rule deliberately does not say

- **It does not say two seats must agree.** R1 constrains `w` against `w′` for
  a *fixed* seat. Nothing requires `P(w, Margaret) = P(w, Dennis)`: different
  private cognition is expected and is the point.
- **It does not say a private value must be absent.** A seat may hold its own
  private values; it must not hold other seats' private values. Absence is one
  way to satisfy R2, not the only one.
- **It does not say how much a page discloses.** That is a different question
  with a different answer — `UseFloors.agda` shows that a page passing every
  minimum-information test can still leak the witness. "Enough for what?" and
  "permitted for whom?" are separate, and R1–R5 only answers the second.
- **It is not a noninterference theorem.** That is §7.

== 5. Three cases, applied

These are the repository's own fixtures. Each is a place where the rule bites.

=== 5.1 The cursor

Dennis reads the board. Margaret walks to the tin and takes the key, unwitnessed.
Dennis's page must not change: not the drawn room, and **not the request number
he will submit next**.

The tempting error is that `next` is "just sequencing". It is not: it is a
count of accepted inputs in the journal, so it rises when anyone acts. That
makes it an observation of another seat's private action, and R2 forbids it.

Today Rust gives each seat its own numbering (`me.accepted + 1`), and
`leak-control` mutates that expression to depend on `len_checks` and requires
the paired test to fail. That is the rule's first real test, and it is a test
of the implementation, not a proof.

=== 5.2 The second voice

Jean and Len both say the key was behind the tin. Whether Len *read it* or
*went and looked* is a real difference in the world (one sighting or two), and
it is invisible on both pages until someone asks. `ask` discloses it, and after
that it is released to the asker only — the other seat's page must not change
because one seat asked.

`Disclosure.agda` also fixes a tense rule: listening again retires the old
answer. A later account may change what a person believes; it must not
silently rewrite what they previously heard. That is R4 stated in time.

=== 5.3 The frame

`lightAt(cell, seat)` is the projection. A patient sees a cell as dark unless a
lamp is within its radius **and** within six rows of the patient's own position;
staff see further; the author sees everything. The fog drawn from that function
is the rule, not an illustration of it.

R5 is the reason this matters: the torch the patient carries brightens cells
around them, which is correct and is *also* a channel. If the torch moved with
another seat's position, the fog would disclose it. The demo draws one walker
for this reason, and its test fails if the page's code mentions a `Session`.

== 6. Where each consumer currently stands

[cols="2,1,3",options="header"]
|===
| Consumer | Conforms? | Basis

| Rust `view.rs` + `render`
| **tested, not proved**
| One shell mutant (cursor via `leak-control`), a paired-run byte comparison,
  and — since PR #16 — a structured `sop-seat-frame` stream compared across four
  paired histories. No proof over the real `Action` set.

| Agda pantry
| **proved for a smaller model**
| `TwoSeats.strip` commutes with every action of *that model*. The model has
  fewer actions than Rust and starts after the pair of lines is spoken.

| `ward4.html`
| **partly, by construction**
| One seat's fog is drawn from `lightAt`; only one walker is drawn, because
  another resident's position is exactly what the rule withholds. No test
  compares two worlds.

| `sektor4/`
| **out of scope**
| No seat concept. It is a separate game that happens to share a repository.
|===

== 7. What is claimed, and what is not

**Claimed.** R1–R5 are stated precisely enough to be argued with, and each has
at least one fixture in this repository that exercises it.

**Not claimed.**

- **No noninterference theorem.** `TwoSeats.agda` proves a commutation result
  for a small machine. It is not a proof about `Session`, and the gap is not
  clerical: the Rust machine has more actions and the Agda model starts
  mid-conversation.
- **No refinement.** Nothing shows that Rust implements the rule, or that the
  Agda model refines `Session`. `Umwelt.Host` says refinement is *a premise*,
  not a consequence of deterministic playback.
- **No frame-level evidence at all.** §5.3 describes a design, not a test. The
  demo has never been compared against a second world.
- **`leak-verdict: unverified` stands.** A mutant being caught shows the test
  can fail. It does not show the rule holds for the mutants nobody wrote.

**The nearest thing to a caveat that matters:** R2 is quantified over *all*
values private to other seats, and today nobody has enumerated that set for
`Session`. The list in `view.rs` is the implementer's belief about it, and a
field missing from that list would be a leak that every current test agrees
with.

== 8. What would move this from prose to evidence

In order, cheapest first. Each is a *test of the implementation*, and none of
them is a proof.

1. **Enumerate the private set** — _done_, link:private-set.md[private-set.md].
   Every field of `Session` and `Resident`, the two fields that carry two
   channels at once, and seven channels that no field owns (the receipt, the
   rejection reason, the cursor, the ticket, timing, Elixir crash reports,
   reconnect cost). It found no leak in the offered actions and one row,
   `journal`, that rests on a doc comment rather than a test.
2. **Two worlds, one page.** Generalise the paired-run test from the cursor
   mutation to a world difference that touches each private field in turn, and
   require byte equality. `leak-control` mutates the cursor; every other row of
   link:private-set.md[the private set] has no mutant, including the phase
   advance — a shell control for that was attempted and withdrawn, and the
   Creusot refusal is the only coverage it has.
3. **Frames** — _partly done upstream_. The console gained `--frames m|d`
   (PR #16): one seat's initial view and permitted updates as `sop-seat-frame/1`
   JSON lines, with `one_seat_frames_release_only_that_seats_page_and_responses`
   asserting that four paired histories produce identical resident streams
   before the question. That is R1 and R3 tested on a **structured page** and it
   is a real gain over the two shell mutants. It is **not** §5.3: a
   `sop-seat-frame` is not a drawn frame, no fog has been compared, and the
   rendering lane still has no evidence. The rung that remains is the pixel
   one — and it now has a fixture to draw from (`dennis-recording.frames.jsonl`)
   instead of invented furniture.
4. **A second implementation of R1, independently.** If the Agda model and the
   Rust test disagree about a case, the rule is under-specified, and finding
   that out is cheaper than discovering it in a renderer.

== 9. Revision

This file is superseded when a case appears that R1–R5 cannot decide, or when
the private-set enumeration in §8.1 contradicts a claim above. Say which case,
and keep the old rule legible rather than quietly rewriting it.
