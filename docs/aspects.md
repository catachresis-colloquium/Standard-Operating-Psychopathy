= Aspects Pillar — what this repository wears

// SPDX-License-Identifier: CC-BY-SA-4.0

[.lead]
This repository has **no `src/aspects/` declaration**. Under the estate's
Aspects Pillar that means it has *not said* which cross-cutting capabilities it
wears, which -iser (if any) delivers each, or where a proven invariant stops.

It does, however, already wear several. The recon below is what exists; the
declaration is what is missing. Nothing here is an augmentation yet: no Idris2
ABI, no Zig FFI seam, no -iser manifest.

== The estate's definition, for the record

An aspect is a capability woven in from a specialist language without adopting
that language wholesale. Each is delivered by an **-iser** through
`manifest → Idris2 ABI → Zig FFI → target codegen → build/run`, and is meant to
be addable, removable and reversible. `src/aspects/` records which are worn.
The `invariant-path` tool is the conscience of the pillar: it traces a proven
invariant from its ABI into host call sites and flags where a guarantee is
carried further than it was proved.

That last sentence is the whole reason this repository can adopt the pillar
without embarrassment. **The noninterference claim is exactly the kind of
property that drifts when it crosses a seam**, and this repository already has
a home-grown `invariant-path`: the release rule, the `ask-second` distinction,
and the `leak-verdict: unverified` label.

== Recon: what is actually present

[cols="1,2,2",options="header"]
|===
| Concern | Present, and where | State

| **Information flow / noninterference**
| `Shared` vs `Cognition` in link:crates/sop-ward/src/view.rs[view.rs];
  `leak-control` in link:verification/check.sh[check.sh]; the Agda pantry
  (`Disclosure`, `TwoSeats`, `Compresence`, `UseFloors`); `tools/ward4.html`'s
  `lightAt(cell, seat)`
| **tested** in Rust mutants, **proved for a model** in Agda, **proposed** for
  pixels. This is the load-bearing aspect.

| **Integrity / attestation / provenance**
| `roots` and sighting counts (`sighting_count`); `Resume.agda`'s
  page-plus-two-answers minimality; Creusot `ensures` on `kernel.rs`; digest-
  pinned prover image; the author console's explain view
| **proved for a model** (`Resume`), **solver evidence** (Creusot),
  **proposed** for a durable receipt

| **Fault tolerance / supervision**
| `Ward.Sessions` `DynamicSupervisor`; `Ward.Session` as `:temporary` and
  deliberately *not* restarted; a dead worker is reopened from the request log
  without recomputing rules
| **tested** (worker loss, replay failure, seat separation); **not** an aspect
  in the AOLD sense — it is hand-written OTP, not `otpiser`

| **Observability**
| The author console: full explanation, per-seat pages, the enaction observer
  probe. No logging, metrics or tracing of its own
| **implemented** as an authoring front-end; **absent** as an operational
  aspect. Nothing in this repo exports a metric or a trace.

| **Security**
| Seat keys are local OTP handles, explicitly not credentials; the console is
  a trusted local rehearsal tool; CodeQL/Sonar/GitGuardian on the new JS
| **stated as out of scope**; GitGuardian/CodeQL gates present
|===

== Synthesis: three aspects this repository should declare

They are not equal in size, and only one of them is the project's own idea.

=== 1. Information flow — the aspect that *is* the project

The one claim worth an ABI. Today it exists three times over in three
languages: `view.rs` types, the Agda pantry, and a `lightAt` function in a
demo page. Three implementations of one rule is precisely the drift
`invariant-path` is written to catch.

The honest declaration is a **release rule** as the single source: what a seat
may observe, given shared state and that seat's cognition. Every consumer —
Rust console, Elixir session, demo page, future renderer — reads it. Nothing
recomputes it. That is entry 03's engineering rule stated as an aspect.

- *Not yet*: no ABI, no -iser. The near-term move is not to build one, it is to
  make the three existing implementations answer to one written rule.
- *Test*: extend `leak-control` from bytes to **frames**, per
  link:docs/rendering.md[docs/rendering.md] §7. That is the cheapest real
  evidence that the rule survives the seam to pixels.

=== 2. Integrity — provenance that can be replayed, not just displayed

`Resume.agda` says the page plus two answers suffices for every future
sequence, and `sighting_count` already exposes a real function of provenance.
The missing piece is a durable, versioned private state — the milestone table
calls it M2's "versioned private persistence".

- *Drift to avoid*: a receipt that attests *the bytes were produced* is not a
  receipt that *the release rule was obeyed*. Those are different invariants
  and the second is the one this project needs.
- *Test*: a crash-restart that resumes from private state and then passes the
  same leak-control as a fresh session.

=== 3. Observability — the one that is genuinely missing

There is an author console and no telemetry. For a single-machine rehearsal
that is fine. For M2's "two separately admitted clients lose a connection" it
is not: you cannot debug a leak you cannot see, and an observer that logs the
wrong thing is itself a leak channel.

- *The trap, named*: `docs/design-journal.md` entry 03 records the enaction
  probe where the author's source reference moved 3 → 4 on an unseen event.
  Correct provenance, wrong seat cursor. **A log line is an observation.** Any
  observability aspect must be split by audience — author-only, or seat-safe —
  before it is wired.

== What not to do

- Do not declare `src/aspects/` with empty sub-pillars to satisfy a template.
  An aspect you do not wear is worse than an unlit one.
- Do not wrap the pantry in an -iser because the pillar exists. The proofs are
  Agda and the gate is `verification/check.sh`; that is a proof pipeline, not
  an AOLD seam.
- Do not let the rendering lane acquire an aspect. A renderer receives a page;
  it must not compute one.

== Next step, in focus order

1. Write the **release rule** down once, in one place, as the thing all three
   implementations answer to. (Prose first — it is a specification, and the
   repo's discipline is to say what may be said before implementing.)
2. Extend `leak-control` to drawn frames. (Days; needs `--frames`.)
3. Declare `src/aspects/integrity` only when the durable private state exists
   to be attested.

Nothing in this file is implemented, tested or proved. It is a survey and a
proposal, and the labels above say which is which.

== See also

* https://github.com/catachresis-colloquium/.github/blob/main/src/aspects/README.adoc[The Aspects Pillar]
* https://github.com/hyperpolymath/iseriser/blob/main/docs/ATLAS.adoc[The -iser Atlas]
* https://github.com/hyperpolymath/invariant-path[invariant-path] — the claim-path conscience
* link:../docs/theory-of-mind.md[What this repository claims about other minds]
* link:../docs/rendering.md[Drawing the ward] — a renderer is a release channel
