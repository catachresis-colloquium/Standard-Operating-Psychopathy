# From Sektor 4 to St. Jude’s

**Design and migration audit · 12 December 2026 · baseline `9e4f852`**

The repository has a playable **single-player bunker simulation**. The proposed game is about **living in the ward as one resident, with incomplete knowledge of everyone else**. The strongest part to keep is how residents respond to their environment. The largest change is deciding who can see, know and do what. Porting the bunker screen for screen would preserve the wrong player role.

| Measure | Finding at the baseline |
| --- | --- |
| Branch vs repository | `HEAD` and `origin/main` were identical: 0 commits ahead, 0 behind, no unmerged files. Only `main` was advertised on the remote; no open PRs. The [three commits since the initial import](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/compare/e50645c...9e4f852) changed only Dependabot and CI. |
| Example first milestone (vision p. 7) | **0 of 3 playable as described:** the unsupervised Day 1 ward, locked pantry puzzle and interactive dayroom corkboard. The prototype has related mechanics, but none of these three interactions. |
| Proposed technology | **0 of 4 present:** no Rust simulation, Creusot/Pearlite verification, Bevy client or Elixir multiplayer service. This counts deliverables, not a percentage of creative work or an estimate of time remaining. |

**Sources.** “Vision” refers to the supplied seven-page *Standard Operating Psychopathy: Game Design Vision Document* (Google Gemini PDF); “Model 5” to `model_5_lore_draft_the_exposure_fracture.md`. Both are external drafts, not competing Git changes. The stack is the requested destination, not something the drafts establish as implemented.

## What conflicts with the current game

| Area | What runs now | What the vision changes |
| --- | --- | --- |
| Setting and opening | A German-language surveillance terminal, numbered subjects, day **3,689** since collapse. The shift starts with digging and power management. [Briefing](../sektor4/index.html#L89-L112) · [clock](../sektor4/config.js#L4-L15) | **Replace the opening.** Start with the missing tea trolley and absent staff; the first shortage leads to the pantry. Damp grey-green should warm as the ward is cared for. Keep the cutaway, not the permanent CRT filter. The old display could survive as a maintenance screen. Vision pp. 1–2, 7. |
| Player and knowledge | A single operator can inspect any resident present, including their thought, trait, needs and utility score. [Inspector](../sektor4/ui.js#L143-L181) · [render loop](../sektor4/main.js#L410-L427) | **Reverse the perspective.** Bind each player to one resident. Keep physical facts common but vary labels, available actions and felt atmosphere (the resident’s *Umwelt*). Another person’s skill, intention or reason for refusing is not public. Keep the old inspector for debugging only. Vision pp. 4–6. |
| Shared memory | The [Blackboard](../sektor4/world.js#L15-L30) is an internal list of work orders, hazards and devices. | **Build a separate corkboard.** A recollection can be private, shared selectively or written down in the dayroom. A pinned claim can be mislabelled, moved or destroyed. It neither changes the actual map nor replaces the witness’s own memory. Vision pp. 4–5. |
| Outside and radio | An [expedition](../sektor4/main.js#L149-L225) removes a subject on a timer, then rolls loot and injury. The [tower](../sektor4/main.js#L254-L260) speeds later arrivals. Physical and Crosslink are two views of the **same bunker**. | **Replace the timer as the outside game.** Travel needs persistent hexes, daylight costs, terrain, remembered threats and joint trips. The blackout is in the opposite direction to the [away inspector](../sektor4/ui.js#L151-L159): an explorer loses live **home** updates. A charged two-way radio is not a recruitment multiplier. Vision p. 6. |
| Time and authority | A local, pausable [250 ms loop](../sektor4/main.js#L58-L114) advances a day every 240 ticks, about a minute. The browser owns the world and the [v1 save](../sektor4/main.js#L263-L334). | **Replace the clock and ownership model.** Live play proposes Morning/Afternoon/Night with everyone ready before advancing. Correspondence play resolves one day per turn. The choice is explicitly open, not two modes already promised. Vision pp. 6–7. |

## What to retain or develop

- **Autonomous residents → delegated work.** [Utility scoring](../sektor4/ai.js#L44-L160) already makes hunger, fatigue, stress and light compete with repairs and work. Keep it for NPCs with standing roles. The current AI surveys broken devices across the entire bunker. Instead, first ask what a resident knows, then what they can do, then whether they will do it. A journeyman may recognise a fault without knowing how to fix it. Vision pp. 3–6.
- **Needs and traits → people with histories.** [Four trait names](../sektor4/config.js#L80-L90) are not a character model; `Schlafwandler` has no dedicated AI branch. Add strengths alongside friction, adjustable severity, attributes, learnable skills, at most one lifetime vocation and mutual partnerships. Dependents, animals and caregiving are new. Vision pp. 2–5.
- **Utilities → domestic pressure.** Keep the ideas behind [power, lighting and environmental spread](../sektor4/world.js#L235-L425) and [darkness affecting stress](../sektor4/ai.js#L278-L303). The pantry should buy time, not solve survival: tins run out, the boiler fails and damp spreads. Hidden, two-way house temperament across personal room, ward, neutral shelter and prison is new; a lit tile is not yet a home. Excavation, constant air management and earthquakes need not drive Day 1. Vision pp. 2, 5–7.
- **Arrivals → a social world.** [Newcomers](../sektor4/main.js#L227-L252) already put pressure on supplies. Ordinary households, the ward’s emerging society and the prison as a later mirror rather than a final boss require relationships and persistent places, not just a larger roster. Vision pp. 1, 6.

## How Model 5 fits the vision

**Use the present day in a 1970s-built NHS ward.** This resolves the period ambiguity while retaining the radiators, vinyl and institutional fabric. The locked doors explain the residents’ immediate experience; limited connectivity and curfew explain why the ward and prison had less exposure. That also leaves room for offline households, abundant animals and scarce on-call specialists. Survival is not immunity conferred by a diagnosis. Model 5 §§1–3.

**Keep the cause uncertain.** The repository never establishes a nuclear or infectious cause. Local gas hazards can stay, but a routine mask and [automatic oxygen penalty outside](../sektor4/main.js#L216-L224) suggest a different catastrophe. Let one resident recall the commotion after the 9 pm news, another remember Nurse John’s headache, and someone else find the dead phone. Treat “the staff evacuated” as a plausible recollection, not an opening announcement. This makes the lore playable through private memory. Model 5 §§4–5.

**Decide what still carries exposure.** One compatible rule is that the compromised connected feeds are distinct from an isolated voice radio. That preserves the blackout and makes communication valuable without declaring all technology dangerous. It is a proposed rule, not settled lore.

## Migration: evidence and first boundaries

The entry point [loads seven JavaScript files](../sektor4/index.html#L128-L134). The [npm scripts](../package.json) start a static file server and run Node tests; the [test workflow](../.github/workflows/test.yml) only targets Node. The [README](../README.md#L11-L15) calls the surface feature v0.2 while the package says 0.1.0. Neither denotes a port.

| Layer | Evidence today | Recommended first responsibility |
| --- | --- | --- |
| Rust | No Cargo manifest or Rust sources. [`headlessStart` and `step`](../sektor4/main.js#L597-L607) are useful JS test hooks. | One authoritative, headless rules engine. Apply ordered commands with explicit random state, validate resident ownership and actions, and produce a separate view for each resident. No rendering or wall clock in the rules. |
| Creusot + Pearlite | No contracts, proof targets or verification job. | Specify small Rust functions in Pearlite and check them with Creusot: stock cannot fall below zero; a resident occupies exactly one location; a phase cannot advance before all players are ready. Track proofs separately from tests of transport and rendering. |
| Elixir/OTP | No `mix.exs`, Elixir code, session process, network protocol or durable match store. | Supervise a session per game. Bind connections to residents, order and deduplicate commands, collect readiness, persist accepted transitions and resume sessions. Ask the Rust engine to resolve rules; do not run a second simulation. |
| Bevy | [Canvas 2D](../sektor4/render.js#L10-L32), DOM and Web Audio; no Bevy app. | Send player intentions and render only that resident’s allowed view. Apply local colour and sound cues there. Keep private facts out of other clients’ messages, logs and reconnect data, not merely hidden in the UI. |

## Evidence to preserve before porting

On Node **22.22.3**, `node tools/dom_test.js` passed independently with stubbed canvas. One unseeded `npm test` stopped at [airlock placement](../tools/smoke.js#L201-L208), before the DOM test. In a separate sweep of `node --random-seed=N tools/smoke.js 9600` for N = 1…12, ten passed; **8 and 12** failed [boarding](../tools/smoke.js#L241-L247). Seed 8 accepted an airlock at `(10,4)` but found no path from `(7,11)` to `(10,5)`. This small sample demonstrates variability, not a general failure rate. Separately, the [main Tests run](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/actions/runs/39149188322) reported `startup_failure` with zero jobs, not a failed simulation assertion.

Three isolated checks against the unmodified JS show why a literal port is risky:

| Observed | Regression case for the new rules |
| --- | --- |
| A powered, open door was still [not walkable](../sektor4/world.js#L432-L439). | A closed pantry blocks transit; opening it permits a route through it. |
| An away resident [blocked building](../sektor4/world.js#L170-L173) and [consumed indoor air](../sektor4/world.js#L404-L412). Their old tile fell from 96 to 95.72 after one tick; without them it stayed at 96. | A resident outside must not occupy or consume resources on their old indoor tile. |
| [Restoring the world](../sektor4/world.js#L492-L560) changed one connected battery from 75 to 150 without a tick. [Resident saves](../sektor4/ai.js#L502-L530) omit the goal, path, sleep and progress. `Math.random()` state is not saved. | Restoring must not advance simulation. Replaying the same commands from a checkpoint must reach the same state as uninterrupted play. |

## First playable test: “No tea left”

1. **One ward, two player residents and one autonomous NPC.** Both players see the same locked pantry. Only one remembers the loose window catch. Changing that private memory alone must leave the other client’s messages unchanged.
2. **Make sharing a choice.** Return to the dayroom and pin a note. The other resident can now read the claim; the pantry is still locked. Cooperate to gain access and spend a ration once, even if a command is retried.
3. **Start with live phases.** Two Bevy clients join one Elixir session. One ready signal does not move time; the second advances it once. Reconnecting restores the same resident and only their knowledge. Test replay from a saved phase.
4. **Then add one outdoor hex.** While the ward continues running, the explorer sees only the last known home state without a working radio. Test that before building a whole parish, the prison or asynchronous play.

The slice and live clock above are recommendations. Vision p. 7 also leaves open the exact rules for each resident’s perception and how strongly fatigue, morale and resentment influence willingness. Use the JavaScript build as a reference for behaviour, not a requirement to reproduce the entire bunker.
