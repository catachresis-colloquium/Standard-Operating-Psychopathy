# St Gabriel’s ultraplan: two saves, two screens, one week

**12 December 2026 · Proposed programme · Baseline [`da2ac09`](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/commit/da2ac09f047fe0c3f275d1a287c7ba0eaa6d06c6)**

The first sign this game is working is someone turning to the other player and asking **“Hang on. When did you see it?”**

Build towards that conversation. On the first morning it is about a pantry key. At the end of the week it might be about whether a neighbour is still waiting for help. The stakes change; the player still has to decide whether to trust a report, go and look, or ask somebody else to act.

**Next playable target: the interrupted morning.** Two people play Margaret and Dennis on separate screens. One of them leaves, the host restarts, and they return to the same morning with different memories. They can serve one round of tea or go without. Reconnecting tells Dennis no more about Margaret’s pocket than staying in the room would have.

- **First visible result:** a recording of one resident’s real morning, in blocks. A separate native Bevy client is now the chosen path for live ward graphics.
- **First engineering result:** a private save that outlives the session, not a screenshot or a client replay.
- **First design decision:** find out whether players *use* different information before paying for more rooms.
- **First research result to seek:** show when two histories produce the same *sequence* of permitted observations, not just the same last page.

[Starting point](#starting-point) · [The two saves](#the-two-saves) · [First work packages](#first-work-packages) · [Playtest](#the-interrupted-morning) · [The week](#earning-the-week) · [Proofs and other repositories](#proofs-and-other-repositories) · [Next brief](#next-brief)

## Starting point

The [journal](design-journal.md) records the decisions. This plan orders the work. **The work packages are proposals, not shipped features.** Package IDs are planning labels, not issue numbers or promised dates.

| Present at the baseline | Still missing |
| --- | --- |
| [Rust ward](../crates/sop-ward/src/lib.rs): two rooms, private searches and testimony, one physical key, one tea round, paired readiness. The trusted console can select either resident. | Two independently controlled screens. Jean and Len react to a note; neither yet manages a day. Walking changes rooms, not a route through a building. |
| [OTP session](../server/lib/ward/session.ex): serialises requests, handles latest retries, replaces a lost Rust worker from a live, private log. | Survival of the **session or VM** itself, durable acknowledgements, remote admission, leases and safe resumption. |
| [Sektor 4](../sektor4/) is a separate legacy browser reference. [The isometric grid](../tools/iso.html) draws that game. [Ward 4](../tools/ward4.html) remains a lighting/interior/street demo with invented furniture. The new [`clients/ward-bevy`](../clients/ward-bevy/) native prototype draws the grounds and cutaway from the Rust ward view. | The Bevy app is a trusted local harness, not network multiplayer or proof of pixel-level privacy. The patient/staff/author switch in `tools/ward4.html` remains demonstration-only. |
| [Seven pantry models, ordinary and experimental proof work, authoring preview](../verification/README.md). | No proof that Rust, OTP or a renderer implements the models. No upstream Mathesis grade, Creusot solver result, registered studio profile or psychological model of another mind. |

**Evidence checked for this plan.** On the [`da2ac09` baseline](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/commit/da2ac09f047fe0c3f275d1a287c7ba0eaa6d06c6), local Rust 1.88 passed 15 tests and Node 22.22.3 passed four browser harnesses. On this branch after F1/F2, Rust 1.88 passes all 19 tests and Clippy; `npm test` passes five harnesses. The paired stream control catches a duplicate redacted frame, the cursor control still fails as intended, and the 11-frame fixture conforms to the closed JSON schema. The optional Creusot job was run only in `--test-only` mode, not proved. [Baseline Ward CI](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/actions/runs/48981129061) passed the ward/OTP, Agda, native mirror and studio jobs; its optional solver job was skipped. [Baseline browser CI](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/actions/runs/48981129148) passed. Canvas-stub tests do not establish what pixels or assistive technology a player sees.

## The two saves

Use one experiment from the kitchen table all the way to the network test. A **seat** is the one resident you play. A **release** is something that seat is entitled to learn now.

### Try it today

Run `cargo run --locked --offline` from the root. Start with the key behind the tin. Enter one command per line:

```text
m walk
m tin
m walk
m pin
d read
d listen
m walk
```

1. **A:** stop here. Margaret is in the kitchen. Type `d` to see Dennis’s page. The key is behind the tin.
2. **B:** now type `m take`, then `d` again. Margaret is still in the kitchen. The key is in her pocket. Dennis’s entire page should be identical.
3. For a fair comparison, start two fresh runs. After the seven commands above, add `m take` **only in B**. Then enter `d`, `d ask`, `d walk`, `d tin` once each in both runs. Repeat with `cargo run --locked --offline -- --len-checks`. A and B are **replayed stopping points**, not disk save slots yet.

| Private history | Dennis before asking | `d ask` | `d walk` | `d tin` |
| --- | --- | --- | --- | --- |
| A · Len read the note | Same page | Read it | No new key information | Found |
| B · Len read the note | Same page | Read it | No new key information | Empty |
| A · Len looked for himself | Same page | Looked | No new key information | Found |
| B · Len looked for himself | Same page | Looked | No new key information | Empty |
| **Different Dennis pages across the four runs** | **1** | **2** | **2** | **4** |

**Run on the baseline:** the console and the Rust worker agreed on these pages. A took **seven** accepted actions, B **eight**. A naive feed that sends Dennis one picture per accepted action lets him count the difference, even if the extra picture is identical. This is the first fault to plant. The player feed must not be the host’s recording with the other name rubbed out.

For this one search, a yes/no answer suffices. For *all future conversations in the small model*, [Resume](../verification/pantry/Resume.agda) proves the page plus two private distinctions necessary and sufficient. Neither statement specifies the size of a game save. The ward also needs to recover who has the key, who is ready, and which requests have already taken effect.

### One more question, for the author

Add a second posting. Replace the first `m pin` above with `m pin`, `m remove`, then one of these routes; finish the original script from `d read`. Jean remembers the first note. In every route the scrap goes up, down, up. Try each with and without the final `m take`.

| Route to the second posting | Len says | Distinct original sightings behind the **two reports** |
| --- | --- | ---: |
| Margaret pins the same observation again: `m pin` | I read it | 1 |
| Margaret looks again: `m walk`, `m tin`, `m walk`, `m pin` | I read it | 2 |
| As in the first route, but run with `--len-checks` | I looked | 2 |

**Run as a scratch probe against `Session` and `Session::replay`:** all six histories gave the same initial Dennis page and the same sequence of changes to that page before asking. There were four pairs of answers to *ask + search*, but six triples after adding the host-only `sighting_count(Dennis)`. The probe compared changed views, **not** a transport stream. [Existing Rust tests](../crates/sop-ward/tests/ward.rs) cover the component cases. Preserve the combined six as a regression in S1.

This is why we need three products: **a page to reconnect, a private history to continue, and provenance to explain**. They may share storage. They must not share a disclosure policy. Counting sightings is not a test of independence.

## First work packages

One reviewable change per row. The letters describe work that can proceed in parallel. The arrows are dependencies, not calendar promises.

```text
F1 → F2 → F3 ─┐
              ├→ J1 live seats → J2 interruption → playtest → M3
     S1 → S2 ─┘
```

**One developer:** F1 → F2 → F3 → S1 → S2 → J1 → J2. **Two:** split at F/S; agree who owns changes to the worker before joining. In either case start the [paper playtest](#the-interrupted-morning) now. No sibling merge is on this path.

### F · Let Dennis see the ward (M1)

Follow the [resident screen rule](rendering.md#resident-screen-rule) before choosing art. Keep the existing graphics demos as references, not clients.

| ID | Deliverable | Finish when / deliberately break it |
| --- | --- | --- |
| **F1 · done locally** | `--frames m|d` in the [trusted console](../crates/sop-ward/src/main.rs) writes one [`sop-seat-frame/1`](../verification/seat-frame.schema.json) JSON record per initial view, permitted update or own response. Operator-only queries are not releases. The exporter remains separate from worker and authoring interfaces. | [`one_seat_frames_release_only_that_seats_page_and_responses`](../crates/sop-ward/tests/console.rs) checks the complete length and sequence, the 1 → 2 → 2 → 4 results and a planted duplicate. `verification/check.sh leak-control` catches both the duplicate-frame and cursor mutants. Python’s standard JSON parser accepted fixtures for both seats and all three current openings. Not an OTP protocol or player feed. |
| **F2 · done as review tooling** | [`tools/ward_recording.html`](../tools/ward_recording.html) draws the checked-in Rust `sop-seat-frame/1` recording on a still two-room canvas, with text alternative, file/drop input, slider and keyboard step controls. Visible furniture is fixed; the selected resident’s search remains past-tense text, never a physical key in the scene. The page refuses mixed seats/unknown metadata and warns it contains future frames. | [`ward_recording_test.js`](../tools/ward_recording_test.js) follows the real Dennis morning through memory, stale search, public unlock and tea. Rust regenerates the checked fixture byte-for-byte. This is a jsdom/canvas-stub and text test—not pixel, contrast or screen-reader evidence. No live play, player bundle, seat switch, weather or game rules in JS. |
| **F3** | Compare emitted records, drawing instructions, controls, accessible names and focus; then compare actual pixels in a fixed browser, viewport and font environment. Add the gate beside [leak-control](../verification/check.sh). | The copied/checked pair agrees through listening, then differs on asking. A/B agrees through walking, then differs on searching. Catch a planted early cue, e.g. a tint or tooltip from a private flag. A blank canvas must fail the positive tests. A jsdom pass is not a pixel pass. |

### S · Keep the morning through a crash (M0)

| ID | Deliverable | Finish when / deliberately break it |
| --- | --- | --- |
| **S1** | Define a private, versioned recording: match identity, rules and format versions, complete opening and ordered accepted requests with per-seat numbers. Fix the encoding and bounds. Reuse `Session::replay`; keep the log primary before optimising checkpoints. | For every prefix of the six histories and a full day, restore and finish the same suffix. Compare private state, both pages, reported roots, latest retry and phase. Bind the opening and commands with an integrity check. A damaged opening, torn record, unsupported version, duplicate or gap must not silently start a fresh match. |
| **S2** | Give [Ward.Session](../server/lib/ward/session.ex) one durable writer per match. A worker’s `A` is provisional until storage commits. Publish **nothing** to either seat before commit. On an uncertain outcome discard the worker and recover from the committed record. | Kill the worker, session and VM separately: before commit, after commit before reply, and after reply. Resume from a fresh process. Retrying the latest command spends the ration or advances time **once**, never twice. A failed write cannot leave an uncommitted page visible. A corrupt save stays closed. |

Keep the first implementation single-host. Choose the smallest local transactional store that passes S2. Test concurrent open, disk failure and a bounded recovery time on a recorded full day. Keep stored games out of anything served to players. Separate suspend, resume and agreed deletion. An old rules version needs a tested migration or an explicit refusal, never a best guess.

### J · Two people, one morning (M2)

- **J1 — join the two paths locally.** Bind one admitted handle to each separate client. Today the [private Rust port](../crates/sop-ward/src/worker.rs) returns text for the caller. Add a versioned mode carrying F1’s structured response plus any separate update Rust authorises for the other seat. OTP orders, commits and routes; never send both pages to either client or parse console prose. Check a public unlock reaches both, a private search reaches one, and cross-seat requests fail. Race both players for one key: one wins, one finds an empty spot.
- **J2 — interrupt it.** Separate invitation from resumption. Expire and replace lost access, make the previous handle unusable, keep secrets out of status and logs. Disconnect before a question and across a ready vote; restart the host; resume only the original seat. No replay to the client, no automatic second vote. Pause rather than silently choosing for an absent player. Check refusal, timeout and retry paths as well as success.
- **Before an Internet playtest:** review authentication, encrypted transport, replay, request limits, session expiry, recovery ownership, data deletion and logs. Local process references are not network credentials. Sequence tests do not establish timing or traffic privacy. Keep [Idris 2 issue #10](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/issues/10) parked until the session protocol has earned a stable specification and there is a conformance test on each side.

## The interrupted morning

**Run the cheap version now.** A third person operates the terminal privately and shows each player only their own latest page. Give the pair one prompt: *“Nobody has brought the trolley. What do you want to do?”* Allow conversation. Don't tell them to ask Len. Note which decision a report changed, when someone waited, and when a missing cue felt like a bug. Hand-filtering pages tests the design, not software privacy.

**Repeat after J2 with three fresh pairs**, including a keyboard-only run. Change which hiding place is right. Interrupt one seat after the note; separately test lights out without tea. Ask each person afterwards: “What did you see yourself? What did you rely on the other person for? What would you check next?” Record voluntary feedback, not inferred diagnoses.

Proposed bar for moving on:

- All controlled crash, privacy and one-round tests pass. No known private cue or irrecoverable session loss is waived by a good playtest.
- At least two of the three pairs reach lights out without an operator prompting the next action, distinguish memory from current fact, and name a contribution beyond the ready button. This is a design check, not a population estimate.
- If the note never changes a decision, **do not add a parish**. Try charging a little morning time for a fruitless search, with another useful job competing for that time. If the tense is misleading, change the wording first. If one person simply dictates the solution, give the other a decision, not a second lock.

**Historical proposal, superseded by the selected direction.** This plan originally deferred Bevy. The current choice is an isolated native Rust/Bevy client for St Gabriel’s, with the current Rust `View` boundary as the renderer input and the authoritative `Session` kept outside drawing systems. The Bevy client remains optional and separate from the offline/headless ward build; it must not turn the ECS into a second rules engine. The CI window/build check and paired rendered-output/privacy audit are still required.

## Earning the week

First make *tomorrow* possible. Today phase 3 ends the rehearsal. Before Day 2, extend [the clock and stock rules](../crates/sop-ward/src/kernel.rs) to carry a day number, remaining supplies, memories and outstanding work. Resolve a phase exactly once on the second ready vote. Test a retry across midnight and a restore on both sides of it. Compare an evening with and without tea: something should be different at breakfast. Keep the one-day rehearsal as a regression.

These are proposed pressures, **not** seven compulsory puzzles. Make a missed task survivable and let it change tomorrow.

| Day / milestone | Decision people actually make | Evidence before expanding |
| --- | --- | --- |
| **1 · The trolley** · M1–2 | Spend time searching, trust the scrap, ask Len, or leave the tea. | The interrupted morning passes. One key, one ration; a day without tea continues. |
| **2 · The cold end of the ward** · M3 | Do the drying round, delegate it, or spend the afternoon together. Give Jean one standing duty she can accept, defer or refuse. | A neglected room grows damp; care reverses it. Jean acts on facts she encountered, not a global task list. Change an unseen fault and her plan stays put; let her see it and her conduct changes. |
| **3 · The second urn** · M3 | Practise together at the cost of a chore. Later the apprentice may recognise a similar fault, tell the specialist, pin it or keep quiet. | Reading a description is not practice. Recognition is not execution. Joint work needs both present and willing. Withdrawal survives a save. A specialist declining and a novice unable to help can give the same reply without revealing why. |
| **4 · Out of earshot** · M4 | One person crosses the gate for a single persistent outdoor hex. The other chooses what to do at home. Spend daylight returning or use a charge to ask for a report. | Keep phase common. The hatch is no longer in both residents’ `Shared`: show the explorer a dated last report. A home change stays invisible even after reconnect. A radio transmits only the message. Reunion permits fresh observations. No indoor consumption by an absent resident. |
| **5 · A knock** · M5 | Someone in an ordinary household needs help. One trip, two possible uses for the supplies. The cat has chosen the only warm chair. | Staying home and going out both change the next day. A cared-for room feels different without a house score. The person at home has a consequential choice. |
| **6 · Another institution** · M5 | A message from St Leonard’s contradicts a note. Offer help, check the source or wait. | One never-visited place can matter through testimony. No compulsory confrontation, omniscient correction or assumption that two voices mean two independent sources. |
| **7 · Whose round is it?** · M5 | The trolley still hasn't come. Who now notices, makes tea, leaves a cup out, or goes to see who is missing? | Two different weeks produce different routines and relationships without a morality total. Play a generous but imperfect week and a competent but isolated one. Neither should require the author to explain the ending. |

**Scope ceiling, not a shopping list:** two player residents, around six adults, roughly ten rooms, four or five lifetime vocations, one partnership, a cat and a short parish route. Add a room only if it changes what someone can perceive, choose or do. Keep the present-day ward in its 1970s building; the cause of the silence is a writer’s hypothesis, not a diagnostic superpower. A dead phone, a remembered headache and an absent round can remain clues.

**M6 — release candidate.** Two strangers can start, pause, resume, finish and restart a week. Rehearse an upgrade and a refused incompatible save. Record platforms, performance, input and text accessibility, motion/colour alternatives, playtest findings, rights and licence review, and a reproducible build. Cut extra locations, joint trips, decorative effects and alternative clocks before cutting access, recovery, privacy or an ending. Keep live Morning/Afternoon/Night; reconsider correspondence only after observing a scheduling problem.

## Proofs and other repositories

Work in parallel. **Block a claim on its evidence, not a playtest on an unrelated theorem.** A test can expose a bad implementation; it is not a general proof. A model proof does not certify a binary.

| Question from play | Next result and its counterexample | Where it belongs |
| --- | --- | --- |
| Can an unchanged screen betray a move? | Extend [Umwelt.Release](../verification/mathesis/Umwelt.agda) to an ordered output trace at authorised steps, including intentional replies. Show equality at corresponding prefixes for equal initial readings, releases and local inputs. A duplicate on a silent step separates A/B even with equal final pages. | Ward F1/F3 first. [Enaction](hand-offs.md#1-enaction-engine) reviews `enaction-umwelt/1` and the real observer fixtures. [Mathesis](hand-offs.md#2-mathesis) reviews the general result. |
| What is enough to resume, and for whom? | Generalise the two distinguishing probes to a family of future questions. Extra questions can require more retained information. Exhibit the two truthful readers as a collision for an audit query; do not infer a universal six-state machine. | [Epistemic types](hand-offs.md#5-epistemic-types) with S1’s examples. Keep game-specific proof instances here. |
| What does a second voice add? | Separate a swap of origins, a retelling, a new inspection and independent corroboration. Prove a page cannot recover relay depth using equal pages with unequal depths. Test a hint for searching versus identifying the witness. | [Trope checker / particularity](hand-offs.md#4-trope-checker-and-particularity-workbench). A sufficient hint is not a privacy ceiling. |
| Can one person know how without agreeing to do it? | Specify *recognises*, *can perform*, *currently agrees* and *can do together*. A counterexample must keep competence fixed, change consent and prevent execution without disclosing why. | Ward M3 first. Only then consider a shared capability model. This is not yet [theory of mind](theory-of-mind.md). |
| Do the actual Rust rules obey their contracts? | Run the opt-in [Creusot gate](../verification/creusot/check.sh) on `brew`, `advance`, `sightings` and the reciprocal site-door transition. Require the named translated goals, clean proofs and the intended failure of the one-vote mutant. Then target retry/phase composition. | Here. Separate tests, Pearlite parsing, translation, proof and correspondence with Agda. Report an unavailable solver as open. |
| Can a writer explain a wrong recollection without telling a player? | Preserve the four **authoring** openings (tin/drawer × read/checked), deterministic replay and invalid-cause controls. Different from the A/B experiment. Never export the explanation as a resident frame. | [Universal Modding Studio](hand-offs.md#3-universal-modding-studio). Keep `leak-verdict: unverified` until separately evidenced. |

**Order outside this repository.** If only one other agent is available, give it [brief 1](hand-offs.md#1-enaction-engine). Mathesis can review the proposal patch in parallel; ordinary admission waits for a real public dependant, reconciled statements, pinned Guix runs and generated receipts. Guarded and Cubical work remains experimental. Studio and the two research examples need not wait. Use [the reuse review](reuse.md) for IDApTIK's small proof targets, Cytoville’s process boundaries and Slavia’s private character state. Borrow the patterns, not unreviewed code. Defer accelerators until there is a measured bottleneck.

## Next brief

> **F3 only.** The still recording is under [`tools/ward_recording.html`](../tools/ward_recording.html); its canvas-stub tests are not pixel evidence. Compare the actual ordered frame records, accessible text, visible controls, focus and pixels for the paired histories in a pinned real browser, viewport, font and device scale. Confirm that an unsearched tin is indistinguishable in the empty and full hidden worlds, while the resident’s own later search changes the memory panel only when authorised. Plant an early tint/tooltip leak and a duplicated frame; each must fail at its intended assertion. A blank frame must fail the positive picture checks. Keep the recording-only warning on the HTML viewer. Do not connect remote live play yet; Bevy is already selected for the local native client. Record reproducible commands, window/build details and journal entry.

For each later package, name the baseline commit, touched interface, expected difference, forbidden difference, deliberate fault and result. Re-run the affected [verification commands](../verification/README.md#reproduce) and `npm test` for browser changes. Record a skipped gate as skipped. Append what changed our minds to the [journal](design-journal.md#how-to-continue-the-journal); don't rewrite a proposal as history.
