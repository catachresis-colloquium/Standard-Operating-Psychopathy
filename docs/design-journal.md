# St Gabriel’s · design journal

**For people and agents changing the game.** Start with the [morning](../README.md#play-no-tea-left), not the complete state in a debugger. Read the [original audit](transition-audit.md) as a snapshot before the port. These entries explain decisions and how to tell when they stop working. They are not claims that the roadmap has shipped.

## 2026-12-12 · 01 — Waiting for care, becoming needed

**Direction.** *Standard Operating Psychopathy: The First Week at St Gabriel’s*. Ward 4, a present-day NHS ward in a building put up in the 1970s. Nobody has brought the trolley. The first important thing to do is make someone else a cup of tea.

The old bunker gives the player a duty of oversight. Transferring its inspector to the ward would give a resident access to everyone’s motives. That removes the reason to ask for help. Keep the cutaway, competing needs, unreliable infrastructure and decisions made by other people. Lose the all-seeing operator. The title should make us wonder about the institution’s standard procedure, not diagnose the people living in it.

Model 5’s fracture is a **writer’s hypothesis**, not the player’s opening briefing. A missed round, a memory of the commotion after the news, a remark about Nurse John’s headache and a dead phone are different kinds of evidence. Restricted access could have mattered; a diagnosis does not confer immunity. Leave room for ordinary households, the prison and the possibility that the residents have drawn the wrong conclusion. A working isolated voice radio is still a design question, not a declaration that all electronics are safe or dangerous.

Working place names beyond Ward 4: **Dymphna House**, **St Clare’s** school, **St Leonard’s** prison chapel, **Sitha House**. St Gabriel’s gives us a small irony about messages in a world that has lost its means of passing them on. No parish map exists yet.

**Playtest:** After the first morning, can each player name something they relied on the other person for? If the only answer is a second ready vote, the game has not earned co-op.

## 2026-12-12 · 02 — The key was there

**Implemented in the rehearsal.** The [audit](transition-audit.md#first-playable-test-no-tea-left) suggested a window catch. A movable key makes a better first experiment: the person who wrote a perfectly honest note can make it stale by acting on it. There is one key. Margaret may remember the wrong hiding place. A search can give her a reason to pin a note; reading it gives Dennis a reason to search, not a personal sighting. Margaret lays out the cups. Dennis can work the urn. Only one round is available.

Try the [script](../crates/sop-ward/examples/no-tea.txt). Pause after `d listen`. Jean and Len have both said the key **was** behind the tin. Now `m walk`, `m take`, `d`. The right response from the game is **no change** to Dennis’s page. A missing button, a sudden change in music or a gap in his command numbers would answer a question he hasn’t asked. If he had already looked, keep `take` available. Trying and finding an empty spot is a new experience, not an invalid command.

There is a more interesting case than a lie:

| What the host remembers | What Dennis hears | If Dennis asks Len | Different sightings behind the two reports |
| --- | --- | --- | ---: |
| Jean and Len read Margaret’s first note | Tin, tin | I read it | 1 |
| Jean read it; Len went and checked | Tin, tin | I looked myself | 2 |
| Jean remembers the first note; Margaret checked again before reposting; Len read the new one | Tin, tin | I read it | 2 |

The last row rules out a tempting shortcut. “Did you look?” is not “How many sightings are there?” Even two sightings can share a cause of error. **Do not add a confidence bonus for counting voices or tickets.** A later account may change what a person believes; it must not silently rewrite what they previously heard. `ask` refers to the pair this resident heard. Listening again retires the old answer. See the [paired tests](../crates/sop-ward/tests/ward.rs).

**Revisit:** Try this without a tutorial. If players reasonably read the scrap as current inventory, improve the tense, handwriting and physical handling before adding a numeric trust gauge. If they never consult it, make a fruitless search cost a little morning time, not a scripted failure.

## 2026-12-12 · 03 — Same world, different reasons

**Rule.** One physical history must explain both seats. The two people need not feel the same way, have the same options, or even describe the same thing in the same terms. In the rehearsal both rooms overlook the door and serving hatch. Phase, lock, cups and tea are public there. A private memory, a pocket and what a resident last read are not.

The [Umwelt proposal](../verification/mathesis/Umwelt.agda) separates a common readout from cognition, conation and affect. [Rust](../crates/sop-ward/src/view.rs) uses memory and perception, offered actions, and a small change of tone. An offer is **not** a decision or willingness to help. The physical world can be consistent and still disclose too much. A replay sent to both players would be a counterexample.

**Engineering rule:** write down what a person may learn *before* implementing the renderer. Treat every control, rejection, message, sound, timestamp and reconnect field as an observation. Test two histories in which something private genuinely differs. Require the same complete output through every sealed prefix, then show the specific question or inspection that permits a difference. Otherwise a blank screen would pass.

A real [Enaction trace experiment](../verification/enaction/observer.rs) gave a warning. Insert one unseen event. The note, reading time, direct cause and belief value stay fixed, yet the author’s source reference moves from **3 to 4**. That is correct provenance. It would be an incorrect seat cursor. Keep the source; change the recipient.

## 2026-12-12 · 04 — What must survive a save?

**Proved for the small conversation model, tested separately in the game.** There are four private situations behind the very same page: key present/absent crossed with Len copied/checked. Asking and looking can separate them. In that model the page **plus those two answers** suffices for every possible future sequence. Anything that can resume all those conversations must encode at least those distinctions. It need not preserve which sightings supplied the words. [Resume.agda](../verification/pantry/Resume.agda) proves both directions and the archive counterexample.

This makes three quite different products:

- **Reconnect:** give Dennis his page. Do not give him the answers in advance.
- **Resume the simulation:** privately keep what future legitimate actions could reveal. The Rust game has more actions than the model. Today the live OTP process keeps the opening and accepted inputs, not a two-bit save.
- **Explain or audit:** keep enough evidence to reconstruct the roots as well. A compact state that continues to play correctly can still fail this test.

The [trope experiment](../verification/pantry/UseFloors.agda) gives the complementary warning: a full dossier passes every minimum-information test that the useful hint passes. It still leaks the witness. Ask **“enough for what?”** and **“permitted for whom?”** separately. A use floor cannot do both jobs.

## 2026-12-12 · 05 — One authority, two clients, a third audience

**Implemented boundary.** Rust decides what happens. A local Elixir session serialises both seats, owns the Rust port and can replace a dead worker. It never recomputes the rules. Retries acknowledge the latest accepted request without spending the ration twice. The original request sequence is private; a seat has its own numbering. The console is a trusted rehearsal tool that can select either seat. The local OTP handles are not Internet credentials.

**The third audience is the author.** Universal Modding Studio can ask why Margaret changed her mind. In the drawer opening, the first suspicion is wrong and the next inspection corrects it. Dennis’s certainty is about the **words** he read and heard; neither asserts where the key now is. The [authoring preview](../verification/README.md#authoring-preview) can show the full explanation. The game must never send the author’s response to a player. This boundary matters more than a choice of rendering engine.

## 2026-12-12 · 06 — A test must reach the choice it claims to test

**Reference build only.** [The audit](transition-audit.md#evidence-to-preserve-before-porting) found an airlock legal to build but impossible for the selected subject to reach. A “never boarded” failure can therefore be a bad departure fixture, not a failed expedition. The [harness](../tools/smoke.js) now finds a reachable approach, digs the landing if necessary, then exercises the actual boarding, return and save/load paths. Repeating the audit on Node 22.22.3 at 9,600 ticks, seeds 1–12 all boarded, returned and passed save/load, including 8 and 12. Seeds 3 and 4 had no arrivals before the colony died. The harness now says so instead of claiming arrival coverage. This changes no browser rules. Keep the corresponding ward distinction: a permitted attempt is not a guaranteed successful outcome.

## 2026-12-12 · 07 — Two objections, taken as design questions

**Checked for the pantry model.** A conversation with psychologists raised two points worth recording. First, that what this repository does is unusual compared with formal work on theory of mind; that comparison should be made carefully, and it is now written down in [other minds](theory-of-mind.md). Second, that *compresence* is a promising route. That word has three unrelated meanings — trope-theoretic, phenomenological, and Zajonc's mere presence — and only the first has any purchase on the current model. The note separates them; this entry records the experiment.

[Compresence.agda](../verification/pantry/Compresence.agda) reads two of Armstrong's objections as decisions rather than as problems to solve. **Swapping:** two exactly resembling tropes exchange bundles. [`docs/reuse.md`](reuse.md) already proposed the pantry histories here; the fixture now does it. The exchange is a real difference in the author's roots and provably invisible to both seats at every future word — *including* under the percept that would see it, which is refuted inside the file. The answer to Armstrong is therefore a release policy, not a denial that the exchange happened. **Piling:** a retelling adds no particular, so the author's own roots agree. That is empty in the strongest sense available, and the local `Minting` module shows what an anti-piling rule would have to forbid.

The case the game actually needs is neither. A pile is two voices on one particular; a separate pair is two voices on two. That is the distinction `ask-second` exists to disclose, and the reason `no-counter` holds. The fixture also names the tempting gauge: relay depth is a real function of the page, honest, blind to that distinction and loud on a retelling that mints nothing. "Do not add a confidence bonus for counting voices" is now a corollary.

**Why the claims are not vacuous.** This is [entry 06](#2026-12-12--06--a-test-must-reach-the-choice-it-claims-to-test) applied to a proof. The gate's existing `Unmask` and `TicketSwap` controls are exactly the two flips, but they fail inside `Pantry`, before reaching this file — a dependency's theorem, not this claim. So each alternative percept is defined *in* `Compresence.agda` as a well-typed function of the same type, and refuted there.

**Not claimed.** No belief ascription, no nested reasoning, no graded credence, no scaling. Swapping is formalised in machinery this repository already owns — "an undetectable difference is not a real one" is itself a noninterference claim — and importing trope theory brings its open problems along. **Next:** a *use* fixture in the trope checker; the apprentice/specialist relationship is where a we-intentionality reading would have to earn its place.

## 2026-12-12 · 08 — The picture is the easy part

**Reference build only; the ward is unchanged.** A request to see the actions rather than read them, in a blocky isometric style, and to know whether Bevy makes that trivial. It does not, and the reason is not graphics.

**What is trivial.** `tools/iso.html` now draws the Sektor 4 grid as isometric blocks — tiles, dig marks, device states, wired pairs, a 3×5 pixel alphabet for labels. About three hundred lines, no dependencies, no build step, and `tools/iso_preview.js` inlines it into one file. The style costs almost nothing. The existing test harness gained `tools/iso_test.js`, which requires the page to draw a plausible number of polygons and to leave the world byte-identical on redraw: a renderer, not a client. One camera lesson worth keeping: framing the whole 34×22 grid would put most of it off-screen and show solid rock, so the renderer frames the *carved* space. A big view is not a better view.

**What is not trivial.** A picture is a projection, and every projection can leak. Drawing both residents on one map tells Margaret where Dennis is, which her `View` need not say. An avatar that turns toward a drawer is an observation; at sixty frames a second an animation is thousands of unintended observations. A drawn key must not appear in a spot the seat has not looked at, and must not appear *absent* from one either — absence is information. `docs/rendering.md` sets out the three routes and recommends the order: write the release rule for a rendered seat, draw one seat as blocks from a `View` fixture, **then** extend `leak-control` to compare rendered frames for the two-history pair, and only then ask what an engine is for.

**Why not Bevy yet.** It is a heavy dependency in a repository that builds `--offline` with no crates; it wants to own the loop and the state layout, and journal entry 05 exists to keep that authority single. The engine question is really "what is the engine for?" — camera, light and animation, or just seeing where things are. The second answer is a canvas. A renderer should receive a page, never a session.

**Blocker to record.** This environment has no Rust toolchain and cannot reach `static.rust-lang.org`, so nothing here compiles or runs the ward. The pixels are drawn against the *reference prototype* only; no ward renderer is implemented and no Bevy dependency is added.

## 2026-12-12 · 09 — How far the picture goes without an engine

**Reference build only.** A question about the graphical ceiling: how immersive can the inside and the outside become *now*. `tools/ward4.html` answers it by existing — one lattice, three spaces (Ward 4's interior, the street outside, and Sektor 4 built from the real world data), height and occlusion, a sliding door, a walking figure with a torch, dynamic lamps and windows, rain with wet ground, day tints, and drag/zoom.

**The decision worth recording** is not the number of gradients. The lighting function *is* the projection rule. One `lightAt(cell, seat)` decides brightness, and the fog a patient sees is drawn from it; staff get a brighter function, the author gets everything. That collapses the leak check of [entry 08](#2026-12-12--08--the-picture-is-the-easy-part) into a single function rather than a review of every draw call. It also makes the three audiences visible side by side, which is the argument the UMS boundary makes in text.

**What it is not.** The ward furniture is invented, not the Rust rules. No `Session` is read, and `tools/ward4_test.js` fails if the page's code mentions one. Other residents are not drawn, because their positions are exactly what a seat may not see — the absence is the honest part.

**Costs, in order.** `--frames` in the Rust console (~20 lines) to get real pages; draw one seat in blocks from fixtures; extend `leak-control` to compare rendered frames. Bevy stays deferred: nothing in the design needs a camera yet, and an engine that owns the loop is the opposite of a single authority.

## Next experiments, in order

The target is a **seven-day co-op story**, two player residents in a cast of about six adults, roughly ten rooms, a small parish, four or five lifetime vocations, one paired learning relationship, a house with a temperament, and a cat. This is a scope budget, not an inventory of finished features.

| Milestone | Exit question | State today |
| --- | --- | --- |
| M−1 · observer theory | Can we exhibit one history, declare releases and break a bad projection? | Checked model candidates; [upstream reviews](hand-offs.md) pending. |
| M0 · authoritative rules | Can an ordered replay recover private state, not just the displayed page? | In-memory prefixes tested. Contract prover and durable recovery remain open. |
| M1 · pantry | Can two people get tea, or fail to, without a shared inspector? | Terminal rehearsal; Jean and Len react to notes, not yet autonomous. No route simulation. |
| M2 · private co-op | Can two separately admitted clients lose a connection, resume and learn only what they should? | Local OTP port first. Next: versioned private persistence, admission and one-seat Bevy views. |
| M3 · an inhabited ward | Can an apprentice recognise an example but need a willing specialist to act? | Next content experiment; add one standing duty and one consequence of neglect. |
| M4 · one outdoor hex | Can the ward change while the explorer sees only the last home report? | Test blackout, charged radio and reunion before expanding the parish. |
| M5 · the week | Can care change the house and the ending without a compulsory perfect route? | Try the cat, a neighbour and a difficult choice of whom to visit. No global progress meter. |
| M6 · release | Can strangers complete the week, understand a refusal and recover after a crash? | Accessibility, playtests, rights review, reproducible builds and evidence review. |

**Next design test:** the apprentice sees *this* failing urn with the specialist. Later they recognise a similar fault. A second-hand description can support a search, but is not supervised practice. Recognition, execution, consent and the ability of the pair acting together are four separate questions. A successful rehearsal must still let the specialist decline. This extends the pantry distinction without turning the game into a theorem prover.

Live Morning/Afternoon/Night is the first clock. Correspondence play is a separate decision, not a second scheduler to build now. Reconsider it after a real disconnect test and a whole day played by two people.

### How to continue the journal

Append a dated entry when a rule, experiment or playtest changes the direction. Give the player-facing example, the decision and alternative, the evidence or counterexample, and a condition for revisiting it. Label **implemented**, **tested**, **proved for a model**, or **proposed**. Link the change and the test. Keep old decisions legible when superseding them; do not retrofit later certainty into an earlier entry.
