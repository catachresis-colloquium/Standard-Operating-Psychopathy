# Work to land in the sibling repositories

**No sibling repository was changed by this PR.** The game, models and authoring checks can be run without waiting for anyone else. For upstream work, give an agent one block below in the named target repository. `SOP` means a read-only checkout of [Standard-Operating-Psychopathy](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy) containing this work. The tested [code and proof inputs are pinned here](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/tree/c7440ca75c7ef2b91888533c7c240f4b0444e74d). Pin the actual SOP commit used; record any change from the reviewed target revision. Reconcile with current target policy before opening a PR. Never move a whole game, an unreviewed licence, or a claimed grade along with a fixture.

**Order:** publish the Enaction rule first. The Mathesis proposal patch can be reviewed in parallel, but **admission** must wait for the public dependant and observed proof runs. Studio registration and the two research examples are independent. If only one agent is available, start with 1.

## 1. Enaction Engine

Target: [catachresis-colloquium/Enaction-Engine](https://github.com/catachresis-colloquium/Enaction-Engine/tree/cf1a7f1fa114bd624aad9d0660e822fbe6bd87c7). Inputs: [contract](../verification/enaction/UMWELT.adoc), [real store experiment](../verification/enaction/observer.rs), [consumer need](reuse.md#a-request-for-the-shared-engine-not-a-new-subsystem).

> Propose `enaction-umwelt/1` as a small public observer rule, with a stable path and anchor suitable for a Mathesis theory admission. Start from SOP `verification/enaction/UMWELT.adoc`. Review it against Enaction’s existing architecture, extraction rules and CAC contract. The game owns perception and the release vocabulary; the engine owns the instance of the shared observer rule, not any ward semantics. Do not add a runtime crate, a new CAC wire field or a studio dependency.
>
> Add an engine-owned paired conformance test using the real `enaction-trace` store. Freeze a genuinely public prior before hidden changes; do not register a secret as public. Hold the visible event, observation tick, confidence and direct cause fixed. Vary a hidden value, then insert an extra hidden event in one run. Preserve distinct author-only source IDs. Compare the entire **declared** player projection, including offers, acknowledgements and any cursor/reconnect information, at corresponding prefixes. A permitted inspection must distinguish the runs. Require failure of both a late-prior control and a raw-reference-as-cursor control. Test retraction and rebuild with the original priors. Never assert that two reports, tickets or authors prove independence.
>
> Run the trace tests including property tests and the applicable conformance gates. Keep the independent checker experiment separate from these fixtures. Return the merged public repository, commit, path, anchor, exact rule text and test evidence for Mathesis. Until reviewed and public, call it a proposal, not a released interface.

## 2. Mathesis

Target: [hyperpolymath/mathesis](https://github.com/hyperpolymath/mathesis/tree/f9eddf2055a1b5088ea988c5e4da4167bdc338e7/docs/proposals/same-world-ladder). Inputs: [proof map](../verification/README.md#proof-ladder) and [candidate files](../verification/mathesis). Generate the transfer patch from SOP; this checks it against the pinned upstream backup before emitting it:

```sh
# SOP and MATHESIS are absolute paths to separate checkouts.
"$SOP/verification/check.sh" mathesis-patch > /tmp/same-world.patch
git -C "$MATHESIS" apply --check /tmp/same-world.patch
```

> Complete the same-world ladder proposal in Mathesis. Read the owner rulings in `docs/proposals/same-world-ladder/README.adoc` and `docs/theory/README.adoc`. Review and apply the SOP proposal-only patch after `git apply --check`; if the backup has moved, reconcile rather than overwriting newer work. It adds ordinary `Umwelt.agda`, `SameWorld.v`, `SameWorld.lean`, experimental `GlueViews.agda` and a dated README addendum. Keep the original four sketches and their history. Check B3 collapse on **all** quotient points, B5 inverse and transport laws, and the B6 pushout universal property separately. No new proof profile, admission, grade or receipt follows from this patch.
>
> For the **ordinary** admission, first require a real public `enaction-umwelt/1` dependant (repository/path/rule from the Enaction PR). If absent, stop at the proposal PR and report that blocker. Review A0–A3, A5, A6 and the Umwelt extension as general statements. Check the exact quantifiers, the retained starting witness, relation universes, equality, one-step readout and release premises in all three languages. Do not treat parallel re-proofs as independent authorship or as a proof of a Rust binary. Keep A4, all guarded/full Cubical material and the game instance out of the ordinary manifests. Do not introduce an implicit trust exception for `Agda.Primitive.Cubical`.
>
> Promote reviewed ordinary sources only to `verification/proofs/{agda,coq,lean4}` with proper manifests. Recheck under the repository’s pinned Guix environment (at review: Agda 2.7.0.1, Coq 8.18.0, Lean 4.29.0). Run `scripts/check-proofs.sh` for `agda`, `coq`, `lean4`, including the import-cone scan, `Print Assumptions`, `coqchk -o` and Lean axiom audit. Exercise a deliberately broken witness or release. Include the new roots, proofs and reconciled claim scope in `scripts/grade-receipt.sh`; protect the scope of historical runs. Only record actual passing run rows with `just receipt-record`. Pin the claims, author the admissions naming the real dependant, regenerate via `bun scripts/registry/claims-registry.mjs build`, append a `just theory-ledger` note and run `just check`. Return the claim IDs, run links, exact assumptions, remaining differences and **generated** grade. Never hand-edit generated receipts, index or ledger.

## 3. Universal Modding Studio

Target: [catachresis-colloquium/Universal-Modding-Studio](https://github.com/catachresis-colloquium/Universal-Modding-Studio/tree/138bd7b1fb8127939709d06b4d0bb1532dd0eff4). Inputs: [producer, fixtures and policies](../verification/ums), [tested CLI invocation](../verification/README.md#authoring-preview).

> Review the game-owned `sop-ward` 0.1.0 *preview* as a candidate studio integration. Start with ADRs 0015–0019, `crates/ums-profile-sdk/src/preview.rs` and `tests/real_chain.rs`. Run SOP `verification/check.sh chain` with absolute `UMS_PROFILE` and `ENACTION_VALIDATE` paths built from the locked stock workspaces. Preserve the process boundary; no Rust game dependency in UMS, and no studio library in SOP. Keep it experimental rather than inventing a package compiler, migrations, runtime loader or guarantees just to fill a descriptor.
>
> Add a real SDK-path fixture with `ProcessPreviewAdapter` supplying the canonical request via stdin, using explicit operator-owned paths to Python, SOP `verification/ums/runner.py`, the compiled `author` example and validator policies. The CLI test uses `--request` because that CLI passes no stdin. Validate the game model separately: only `scenario=no-tea`, key `tin|drawer`, boolean `lenChecks`, seed 0. No script, executable, witness, confidence or attribution chosen by the mod. Use bounded, cleared-environment processes, two runs, one file per document, byte equality, then `enaction-validate --policies` and `ums-enaction-preview-response/2`. No mind trace is promised. Keep explanations on the author side.
>
> All four openings must agree with SOP; the drawer opening has one mistaken recollection, replaced because of event 2. Check malformed models, stale digest, forged cause with valid digest, replay mismatch and missing validator. Do not turn `leak-verdict: unverified` into a privacy pass. Return a reviewable fixture PR, stock build/test evidence and a list of what full profile registration still requires.

## 4. Trope checker and particularity workbench

Targets: [trope-checker](https://github.com/hyperpolymath/trope-checker/tree/9b24c4178727c321f7d3c52c8a021a02c0571f58), optionally [trope-particularity-workbench](https://github.com/hyperpolymath/trope-particularity-workbench/tree/62ba0df172c88a70225e220587deb66aeae80f8d). Inputs: [IR](../verification/pantry/key-note.ir.json), [control driver](../verification/pantry/check_ir.py), [order argument](../verification/pantry/UseFloors.agda).

> Add a minimal use-floor counterexample with a named place, an original observer, observation context and ticket. `T-Project` the hint with `Withheld`, not `Severed`; keep the current speaker distinct from the original witness. Reproduce the actual `prevent` 0.2 exits 0/0/1/2: search from hint, search from full archive, attribution from hint with first failing coordinate `fate.bearer`, and invalid `Misbound`. Validate the fixture against the schema and compare the canonical and Rust checker paths actually available. In the real TB order show that every floor met by the hint also admits the leaky archive. Label this a boundary case for O6, **not** the missing upper-bound theorem. Do not change the wire or verdict silently.
>
> For WP1 make three matched pairs: two retellings of one sighting; two inspections with the same words; two different notes read by the same people who both truthfully report reading. Name the sortal being counted in each assertion. Swap the hidden bearer, add a retelling, and vary only the permitted question. Record which projections must commute and which deliberately distinguish. State separately what would justify independence. Do not infer it from fresh IDs or multiple implementations.

## 5. Epistemic types

Target: [hyperpolymath/epistemic-types](https://github.com/hyperpolymath/epistemic-types/tree/6eabd05765f5caf033d8d907f1a9c9fbf0be013f). Inputs: [Recovery](../verification/pantry/Recovery.agda), [Resume](../verification/pantry/Resume.agda).

> Generalise the finite example as a theorem about a family of future queries, using `EchoBridge`, `QueryRecovery`, `ObserverSafety` and `ResidueSufficiency`. A compact state commutes with the full reducer; two probe words recover each coordinate of its residue from the resulting observations. Show that a retained extra supports every future observation iff this residue reduces to that extra relative to the initial observation. Require total decoders on the intended domain and specify any defaults off image. Preserve the four-distinct-variants/one-page lower bound and the collision for a historical roots query. Distinguish semantic leastness from bytes, epistemic adequacy from authorisation, and a new release from old noninterference. Add a failing control that erases one probe’s bit. Keep game terms in an example only. Do not claim this is a general type–trope triangulation theorem.
