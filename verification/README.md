# From one world to two personal pages

**Evidence at 12 December 2026.** A machine-checked mathematical result, a test of the game, a successful import into another tool and an upstream proof receipt answer different questions. There is **no** receipt, admitted theory, Creusot proof or proof that the Rust/OTP implementation refines the Agda model in this change. The files here are candidates and counterexamples, not a second rules engine.

## Reproduce

Run from the game root. The actual game and local session need no sibling checkout or package downloads.

```sh
cargo fmt --all --check
cargo clippy --offline --locked --all-targets -- -D warnings
cargo test --offline --locked
cargo build --offline --locked
(cd server && mix format --check-formatted && mix test --warnings-as-errors)
verification/creusot/check.sh --test-only
verification/check.sh leak-control
verification/check.sh ready-control
```

The following are **separate** checks. [check.sh](check.sh) stages fresh sources in a disposable directory. Bash, GNU tools, curl, tar, SHA-256 and Git are assumed. Each source archive is pinned by revision and digest. Set `SOP_ARCHIVES` to an absolute directory containing the corresponding `<name>.tar.gz` files to use a cache; the digests still apply. Nothing is installed into a sibling checkout.

| Command after `verification/check.sh` | Extra requirements | Evidence |
| --- | --- | --- |
| `agda` | Agda 2.7.0.1 with matching primitives; no registered libraries needed | Ordinary gate 12/12 including two candidates; separate experimental modules and all seven pantry modules checked; four intentional failures observed. Not the pinned Guix run. |
| `mathesis-patch > /tmp/same-world.patch` | Git | `git apply --check` against the exact upstream proposal. Five files, proposal directory only. |
| `mirrors` | Native `coqc`, `coqchk` and `lean` on `PATH` | [Native CI passed](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/actions/runs/48915651227/job/150441835534) with Mathesis’s unmodified scripts in scratch, outside Guix. |
| `ir` | Rust and Python 3 | Actual `tropecheck-rs` produced the four expected verdicts below. |
| `enaction` | Rust | Real `enaction-trace` × `sop-ward` paired test passed. Isolated build, not a game dependency. |
| `preview` | Rust, Python 3.11 and `jsonschema==4.25.1` | Four deterministic author runs and malformed-request controls. No validator claim. |
| `chain` | As above, plus the two external CLIs or Cargo registry access for their locked builds | All four openings passed replay, validation, explanation and refusal checks locally and in [stock locked CI](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/actions/runs/48915651227/job/150441835577). |

[CI configuration](../.github/workflows/ward.yml) includes the exact Agda setup, Rust and BEAM versions. `mirrors` is a native CI rehearsal, not a substitute for upstream gates. The Creusot contracts run in [creusot-image.yml](../.github/workflows/creusot-image.yml), in the estate's pinned prover image (`hyperpolymath/prover-images`, by digest); the old opam bootstrap is still available as the `run_contracts` manual dispatch on `ward.yml`, and should be deleted once the image lane has a settled record. The Agda library runs can report `UnsupportedIndexedMatch` in pinned dependencies; the tests require the checker’s success, not the absence of dependency warnings.

## Proof ladder

Start with Mathesis’s [pinned proposal](https://github.com/hyperpolymath/mathesis/tree/f9eddf2055a1b5088ea988c5e4da4167bdc338e7/docs/proposals/same-world-ladder). `SameWorld`, `SameWorldCo`, `Bridge` and `SameWorldCubical` **already existed** there and are not forked here. The ordinary rehearsal stages `SameWorld.agda` and [Umwelt.agda](mathesis/Umwelt.agda) in a scratch copy of the manifest. The proposal export deliberately does **not** edit that manifest.

Write `run(w,xs)` for the state after a finite word. `beh_s(w,xs) = P_s(run(w,xs))`. The distinction on which the game depends is the order of the quantifiers:

- **Snapshots:** for each word there exists some state producing both pages.
- **SameWorld:** there exists one starting state explaining both behaviours on **every** word. It need not be the only one. An empty history and a nonempty history can each show a possible value of an immutable bit while disagreeing about which bit it was. Those snapshots have no such common start.

| Rungs | Checked statements and boundary |
| --- | --- |
| A0–A3 | Deterministic step and pure views, snapshot witness, behaviour witness, stability after input, observational equivalence as greatest bisimulation. Finite-word induction. |
| A5–A6 | `Gaslight.not-same` refutes the converse from snapshots. `Secret.no-leak` requires a preserved relation, equal readout and silent hidden steps; it is not true of every projection. |
| A4 | Behaviour trees and coinductive equality. Separate `--guardedness` experiment. |
| B0–B4 | Cubical bridge, extensionality, equality from bisimilarity, set quotient and the fibre of the joint behaviour (the states compatible with both observations). |
| **B3 extension** | [GlueViews.agda](mathesis/GlueViews.agda) · `Complete.collapse-all` eliminates twice into propositions. Collapse covers **all** quotient points, not just named representatives. The percept must be a set. |
| **B5** | `ua`, `unpack-ua`, `ua-unpack` and `compute` using Cubical Glue. `Residue.identify` identifies the joint fibre with the hidden residue; transport computes the old B4 conversion (`read-back`). |
| **B6** | `Join` is a higher inductive pushout. `Descent.cut/glue` are inverse on maps out and pairs of consumers agreeing on a specified overlap. The instance uses the joint hidden witness, not equal text, as that overlap. This is not corroboration or statistical independence. |

Only A0–3, A5–6 and the ordinary Umwelt development use the proposed §2.1 route. A4 and B are checked separately, **not** promoted to that policy. Full Cubical primitives are additional trusted assumptions to account for in any future profile. `--safe` does not change the owner’s admission policy.

### Ordinary Umwelt extension

[Umwelt.agda](mathesis/Umwelt.agda) needs just the ordinary ladder and builtins. The accompanying [Enaction rule](enaction/UMWELT.adoc) is a draft for a public dependant, not that dependant itself.

1. `Shared.agreement` gives equality of the chosen common readout for every word. Each observer’s cognition, conation and affect can have different types. Shared is not synonymous with physical truth.
2. `Host.replay` and `Host.implements` lift a **one-step commutation proof** `decode(tick(h,i)) = step(decode(h),i)` and both send equations to a witness for all words. Merely running a replay twice does not discharge these premises.
3. `Epoch.indistinguishable` allows different related starts and two different words with equal visible subsequences. Apply it on a sealed alphabet, not across a later inspection that can reveal the difference.
4. `Release.factor` and `delimited` handle intentional observations. Declare the authorised event **before** coding the renderer. `emit(w,i)` yields zero or one event from the pre-state and input. Prove `read(step(w,i)) = next(read(w),emit(w,i))`, with silence the identity. The whole recipient state is then reconstructed from its initial reading and the ordered releases. Equal initial readings and equal release words give equal final readings. Compare corresponding prefixes for intermediate outputs. No theorem about timing, traffic volume or omitted outputs follows.

**Re-proof candidates:** [Rocq](mathesis/SameWorld.v) and [Lean](mathesis/SameWorld.lean) cover the ordinary results, not A4 or B. `SameWorld` corresponds to Rocq `SameWorld` (`sigT`) and Lean `Joint` (`Subtype`); the start state is retained, observation equality is propositional, and Lean `Same` denotes the *one-seat* relation. `Secret.lemma` is `unwind`, `no-leak` is `no_leak`/`noLeak`, `Release.next` is `next`/`stepRelease`. Review universe and proof-relevance differences before reconciliation. [CI on `9ef2749`](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/actions/runs/48915651227) passed the Agda import checks, native `coqc`/`coqchk -o`/`Print Assumptions` and Lean 4.29.0 axiom audit in a temporary tree. That is stronger than the earlier jsCoq and Lean WASM smoke checks, but is not the upstream Guix receipt. The Lean audit adds its own import; do not prepend a temporary WASM prelude to the candidate. See [admission hand-off](../docs/hand-offs.md#2-mathesis).

## The pantry as a counterexample laboratory

The mathematical scene starts **after** two lines have been heard. Reports are trees with two possible observation tickets. It is not a model of walking, rooms, the entire command language or the BEAM. A new second voice here means a new line the listener actually hears; in the game `listen` refreshes a particular resident’s memory.

| Module | What it establishes |
| --- | --- |
| [Pantry](pantry/Pantry.agda) | Arbitrary retelling and borrowing preserve both roots; speaker and place are audible. The listener cannot distinguish a copy from a separate inspection by further retellings. A different place is audible. |
| [Disclosure](pantry/Disclosure.agda) | An explicit event vocabulary reconstructs the listener’s page. A borrow is silent. Checking before it can leave stale memory; checking afterwards can distinguish histories. Asking discloses only whether the second voice was first-hand. |
| [TwoSeats](pantry/TwoSeats.agda) | `strip` from report trees to a smaller machine commutes with every action. The two observers share audible lines but use different private types. One witness accounts for both; the neighbour cannot observe the other’s private answers. A page-only machine for all future actions is impossible. |
| [Recovery](pantry/Recovery.agda) | Using [epistemic-types](https://github.com/hyperpolymath/epistemic-types/tree/6eabd05765f5caf033d8d907f1a9c9fbf0be013f/src/EpistemicTypes): the named place is recoverable, not current presence or the number of roots in general. The first-hand answer is least sufficient for that query, breaks the old noninterference relation and still cannot count sightings. |
| [Resume](pantry/Resume.agda) | A stronger result about **all future pages**: `extra` suffices iff the pair `(present, first-hand)` can be recovered from `(page, extra)`. `check` and `ask` decode it; `strip` supplies the converse. `same-strip` and `complete` identify equality of this compact state on its image with A3’s greatest bisimulation. `separate-four` exhibits all four variants behind a single page. `not-an-archive` refutes recovery of root diversity even with those bits. This is a relative information order, not a file-size bound or a client payload. |
| [Compresence](pantry/Compresence.agda) | Reads two of Armstrong's objections as design questions. **Swapping:** two exactly resembling tropes exchange bundles — a real difference in `roots`, no difference in `View`, and provably no difference at any future word (`unmask-not-blind` refutes the percept that would see it). **Piling:** a retelling adds no particular, so the author's own roots agree (`piling-empty`); the local `Minting` module shows what an anti-piling rule would have to forbid. The central case, one shared trope versus two distinct ones, is invisible on the page and audible only to `ask-second`. Also exhibits the tempting gauge: relay depth is blind to the roots distinction and rises on a retelling that mints nothing, so no page-computed score can be a confidence. |
| [UseFloors](pantry/UseFloors.agda) | Uses the actual [Theorem B](https://github.com/hyperpolymath/trope-checker/tree/9b24c4178727c321f7d3c52c8a021a02c0571f58/verification/proofs/agda/theorem-b) order. Both channels are honest. Every lower bound met by the private hint is met by the disclosure-heavy archive. No such lower bound enforces privacy. Not a general solution to the checker’s O6. |

The Agda gate plants four faults in fresh copies and requires the intended type error (exit 42 **and** diagnostic): mint a new ticket on relay, reveal the originating witness in place of the speaker, suppress the event authorising an answer, or forget the bit needed to answer on resume. A missing compiler or bad import is not a passed control.

[The IR fixture](pantry/key-note.ir.json) declares a 0.2 `prevent` projection. Quality = named place; bearer, context and record of the original observation are dropped; the bond is **withheld**, not falsely rebound to the speaker. The utterance’s speaker is separate. This lowering and the use floors are stipulated, not inferred from Rust or proven equivalent to the JSON decoder.

| [Checker run](tools/src/bin/check-ir.rs) | Exit | Required output |
| --- | ---: | --- |
| Search from a hint | 0 | `p-sufficient` |
| Search from the archive | 0 | `p-sufficient` (and **not** private) |
| Attribute from the hint | 1 | `p-insufficient`, witness `pin-note`, coordinate `fate.bearer` |
| Write a `Misbound` bond | 2 | `validation-fault` at the bond, not ordinary insufficiency |

## Implementation checks

- [Rust tests](../crates/sop-ward/tests) compare both pages and private state on replay, stale attempts, truthful answers with different roots, exact retries and complete console bytes. `leak-control` compiles an altered cursor in scratch and requires the paired bytes assertion to fail; `ready-control` applies the same one-vote advance the Creusot gate refuses on `kernel.rs` (`margaret && dennis` → `margaret || dennis`) and requires the clock assertion to fail for that reason specifically, so a build error or a missing test cannot pass as detection. It is a separate CI step, so its failure is distinguishable from fmt, clippy, test or build. Neither control is a proof. [OTP tests](../server/test/session_test.exs) use the real port, including worker loss, replay failure, seat separation, concurrent access to one key, redaction and teardown.
- The doorway contract fixes the destination for each of the two `SiteLayer` values. The cutaway integration tests separately exercise the threshold, projections, released pixels, and return to the live ward worker. A checked proof of the new contract requires the pinned Creusot run.
- [Pearlite](../crates/sop-ward/src/kernel.rs): the [separate verifier](creusot/Cargo.toml) points at the live module. Stock and phase are tested for all byte/flag combinations; ticket comparisons have boundary examples. The one-vote mutant compiles and fails an executable assertion. The five `ensures` clauses were syntax-checked separately with Pearlite-syn 0.15.0. `verification/creusot/check.sh` without `--test-only` requires matching Creusot 0.15.0, Why3 and provers; it exits 3 if `cargo-creusot` is absent, and it is now given a real run by CI in the pinned prover image (`cargo-creusot 0.15.0`, `Rust toolchain nightly-2026-08-03`). A green run asserts, in order: the executable control catches the one-vote mutant (`This is NOT a proof`); the clean module translates, and the named goals `advance`, `brew`, `sightings`, `visible_board` and `traverse_site_door` appear in translation; `cargo creusot --only prove` reports `Proved (3–N files)`; and the mutant is **refused** with `Goal Coma.vc_advance: ✘`, `proof failed` and `Error: 1 unproved file`, with no other goal failing. That is solver evidence about the contracts as written. It is not a refinement proof, it does not touch the Agda model, and a timeout alone does not refute a proposition. The reason line and the goal list belong in the run's job summary, which the workflow writes.
- [Enaction observer probe](enaction/observer.rs): the key location is not a common prior. A late registration leaks `1000` versus `0`. Inserting a hidden Take changes `BeliefView.source` from 3 to 4 despite equal text, confidence, direct cause and tick. Dennis’s page stays the same until he searches. The private trace is rebuilt, not passed to either seat. This is a sparse integration test, separate from CAC validation.

## Authoring preview

**For the designer only.** The [request](ums/no-tea.preview.json) uses the studio’s `ums-enaction-preview/1` envelope and a separate [closed game schema](ums/model.schema.json). Seed is fixed at 0. No script, path, authority or evidence ID is editable. [the Rust preview runner](tools/src/bin/ward-preview.rs) reads a request from stdin (SDK shape) or `--request` (CLI shape), invokes the [Rust author example](../crates/sop-ward/examples/author.rs) and writes one new file, not a stream of JSON objects.

```sh
# With Rust 1.95.0 and the locked verification dependencies:
verification/check.sh preview                 # local producer, no external tools
verification/check.sh chain                   # build pinned CLIs with --locked (CI: Rust 1.95)
# Or supply BOTH absolute paths, e.g. to a pair built by the respective projects:
UMS_PROFILE=/path/to/ums-profile ENACTION_VALIDATE=/path/to/enaction-validate verification/check.sh chain
```

To read the explanation yourself, set `UMS_PROFILE` and `ENACTION_VALIDATE` to trusted binaries, then:

```sh
cargo build --offline --locked --example author
cargo build --locked --manifest-path verification/tools/Cargo.toml --target-dir target --bin ward-preview
"$UMS_PROFILE" preview --runner "$PWD/target/debug/ward-preview" \
  --validator "$ENACTION_VALIDATE" --policies "$PWD/verification/ums/policies.json" \
  --runner-arg=--request \
  --runner-arg="$PWD/verification/ums/no-tea.preview.json" \
  --runner-output-flag=--emit-epistemic --explain
```

[check-preview.rs](tools/src/bin/check-preview.rs) tries tin/drawer × copied/checked. The producer rejects malformed models even when the general envelope allows them. A real [UMS adapter](https://github.com/catachresis-colloquium/Universal-Modding-Studio/blob/138bd7b1fb8127939709d06b4d0bb1532dd0eff4/crates/ums-profile-sdk/src/preview.rs) runs the producer twice, compares file bytes and invokes [Enaction’s validator](https://github.com/catachresis-colloquium/Enaction-Engine/blob/cf1a7f1fa114bd624aad9d0660e822fbe6bd87c7/crates/enaction-contracts/src/bin/enaction-validate.rs) with [policies/1](ums/policies.json). Require response/2 schema, canonical output bytes and the right explanation. Controls: edited source with stale digest, old supersession cause with **recomputed** digest, undeclared private field. Each must return validator exit 1 at the intended rule and path.

**Interpretation:** this is a fixed experiment, not a registered UMS profile. Tick 0 is the opening; later ticks count accepted inputs. The runner records selected observations, not every command. It maps Margaret’s recollection to a suspicion. The first search replaces belief 1 because of event 2. In the drawer opening one belief diverges from world truth; in the tin opening none does. Dennis has certainty about the note and the answer, not the location now. The producer owns the truth table for these time-qualified atoms and the confidence choices. The validator cannot certify those choices. There is no nested belief model, mind trace or independence claim. UMS correctly reports **leak-verdict: unverified**.

**Build distinction:** local end-to-end tests used actual CLI sources at the linked revisions, compiled in a scratch Cargo workspace with offline path dependencies and reduced features. The default `chain` route instead builds from the original archives and lockfiles; the normal registry-backed build also passed on GitHub Actions. Neither tool is linked into the game. See [review notes](../docs/reuse.md) and [upstream tasks](../docs/hand-offs.md).

## Structured data

Run `bash verification/check-formats.sh` with the kyq and ijson-jcs revisions pinned in the Tests workflow. GitHub workflow and Dependabot files use the KYAML subset with their required filenames. Tracked JSON uses JCS with one final LF. Each seat-recording line is one canonical object, in the original release order. The recording viewer also accepts existing v1 recordings with the previous object key order.
