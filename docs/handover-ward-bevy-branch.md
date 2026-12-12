# Handover prompt — Ward graphics / Rust + Bevy (12 Dec 2026)

> **Paste the prompt below into the coordinating chat.** It is written as an instruction to the next agent, not as a claim that all work is complete.

---

## Prompt for the coordinating agent

You are continuing work on **Standard Operating Psychopathy**. Read this handover and inspect the named PRs/files before editing. Do not assume the graphical client is finished, do not merge competing implementations without comparison, and do not claim a proof or build that was not run.

### User’s direction and scope

The user corrected the implementation direction explicitly:

- The **St Gabriel’s ward game** should use **Rust for rules, Pearlite/Creusot for contracts, and Bevy for its native graphical client**. Do not substitute npm, Bun, Node, or another JavaScript runtime for the ward client.
- Scope selected by the user: **Ward game first**. Keep Sektor 4 as a separate legacy browser prototype for now; do not silently expand this task into a full Sektor 4 port.
- The graphical goal is an exterior hospital/site view, with top-down and isometric projections, then an entrance transition to a cutaway hospital/ward view.
- The renderer must receive only the chosen resident’s permitted `View`; it must not draw the `Session`, journal, other resident’s position/private state, or current hidden key location.

### Important coordination: there are already related open PRs

At handover time, GitHub showed these open PRs:

- [PR #25 — Add playable Bevy ward cutaway for one local seat](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/pull/25), branch `playtest/bevy-ward-cutaway`. It adds `crates/sop-cutaway/`, a separate locked Bevy app which consumes a released Rust `Scene`/seat view. Its `ward` check was reported failing at the time checked; other listed checks passed, including contracts. Inspect its current checks and implementation before selecting a path.
- [PR #26 — Add native parish map, two-way gate and local scout saves](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/pull/26), branch `playtest/parish-gate-resume`. This is adjacent M4 work, not the Ward renderer.
- [PR #27 — Add a handover for the session](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/pull/27), branch `arena/7d836f66-standard-operating-psychopathy`. It contains `docs/handover-2026-12-12.md`; read it for prior session context, but note that parts of it predate the user’s explicit choice of Rust/Bevy and must not be repeated as current direction.

This branch adds a **second candidate Bevy client** under `clients/ward-bevy/`. That overlap is intentional context for review, not a request to keep two clients. Compare it with PR #25 and choose/merge one implementation. PR #25 appears further along and has a committed lockfile; this branch’s new Bevy app was **not locally compiled**. Prefer the stronger, verifiable path rather than preserving redundant crates for their own sake.

### What this branch contains

This branch started at `8012e43` (the old PR #16 merge) and was initially behind `main`. It has now been merged with current `origin/main` for the handover PR; inspect the final PR head before relying on this statement.

Current branch changes made for the Rust/Bevy direction:

1. `clients/ward-bevy/Cargo.toml` — standalone Rust workspace, exact Bevy `0.16.1`, path dependency on `crates/sop-ward`. It is separate so the existing dependency-free/offline core build is not forced to resolve Bevy.
2. `clients/ward-bevy/src/main.rs` — native 2D Bevy prototype. Starts on authored St Gabriel’s grounds; `T` toggles top-down/isometric, `E` enters/leaves the ward cutaway, and keys `1`–`9` select actions currently offered in the Rust `View`. A trusted local `Session` harness applies actions; the render/update systems read only the selected resident’s `View`. The scene has fixed map geometry, two ward rooms and public fixtures; it does not draw the physical key or the other resident.
3. `clients/ward-bevy/src/site.rs` — visual grid projection and doorway cell coordinates. The domain layer transition itself is delegated to `sop_ward::traverse_site_door`.
4. `crates/sop-ward/src/kernel.rs`, `src/lib.rs` — adds `SiteLayer` and `traverse_site_door`, with Pearlite `ensures`, public re-export, and unit cases. This contract is for reciprocal discrete layer selection only—not rendering, noninterference of pixels, accessibility, or network behavior.
5. `verification/creusot/check.sh` — adds `traverse_site_door` to translated proof targets. `verification/README.md`, `docs/rendering.md`, `docs/ultraplan.md`, `docs/design-journal.md`, and `README.md` distinguish the new local prototype from the legacy HTML tools and state the actual limits.
6. `.github/workflows/ward-bevy.yml` — independent Bevy format/check/test workflow, Rust 1.88.0, intended to use the runner’s registry access. The sandbox could not resolve Bevy dependencies, so the workflow has not yet been run for this branch.

### Verification evidence and limits

**Ran successfully in this sandbox using the temporary Rust 1.88 toolchain at `/tmp/sop-ultra-eVxOZx/tools/bin`:**

- `cargo test --offline --locked` on the existing root ward workspace: **19 tests passed** (1 lib, 1 worker, 6 console, 11 ward).
- `cargo clippy --offline --locked --all-targets -- -D warnings`: passed.
- `cargo fmt --all --check`: passed; Bevy crate format check also passed.
- `verification/creusot/check.sh --test-only`: the executable one-vote mutant control passed. **This is not a Creusot proof.**
- Built `sop-ward` as an rlib and compiled `clients/ward-bevy/src/site.rs` tests directly with `rustc`: **2 tests passed** (projection and reciprocal doorway model).

**Not verified:**

- `cargo check --offline --manifest-path clients/ward-bevy/Cargo.toml --all-targets` fails because Bevy is not cached (`no matching package named bevy found`). The sandbox has no access to crates.io; no claim is made about the Bevy crate compiling or the native window running.
- Pearlite syntax/translation and full solver proof for the new `traverse_site_door` clauses were **not** run. The current local executable control is only a test. The optional/pinned Creusot CI proof must be checked before calling this proved.
- No real Bevy-window, pixel, privacy/leak, keyboard accessibility, or screen-reader audit has been done.
- The local Bevy harness keeps `Session` in the trusted same-process host. This is not a remote multiplayer client, authenticated transport, or durable save.
- No locked dependency graph was generated for `clients/ward-bevy` in this sandbox. PR #25’s `crates/sop-cutaway/Cargo.lock` may be a better production starting point.

### Required next actions

1. Fetch/check the final head of the PR created from this branch and the current state of PR #25/#27. Don’t merge or close another PR without explicit direction.
2. Compare `clients/ward-bevy/` with PR #25’s `crates/sop-cutaway/`. Select one Rust/Bevy implementation; avoid maintaining two equivalent applications. Check PR #25’s latest failing `ward` step before using its result as evidence.
3. In the selected client, preserve the boundary: host resolves state/actions; renderer consumes a seat `View`/released `Scene` only. Keep the outside map/cutaway as authored presentation until outdoor rules exist—do not imply the Rust ward simulates the grounds.
4. Run the dedicated Bevy CI build on GitHub Actions, obtain/commit a locked dependency graph, and fix compile/test failures before describing the client as runnable.
5. Run the actual Creusot translation/proof gate for `traverse_site_door`; distinguish `--test-only`, Pearlite syntax, translation, solver result, and a proof receipt.
6. Keep the existing Sektor 4 browser app explicitly separate. No further Bun/npm migration is intended for the Ward client; don’t accidentally describe its browser-only reviewer/reference pages as the native game.
7. After the implementation stabilizes, do the Bevy-window visual/accessibility audit and paired hidden-history rendering test. The present `View`/unit tests do not establish pixel privacy.

### Architecture reference points

- Ward source of truth: `crates/sop-ward/src/lib.rs`, `view.rs`, `kernel.rs`.
- Existing contract runner: `verification/creusot/check.sh`; current full solver status is branch/CI-specific.
- Rendering constraints: `docs/rendering.md` and `docs/release-rule.md`.
- Existing old reference pages (not the ward client): `tools/ward4.html`, `tools/iso.html`, `tools/ward_recording.html`.
- Sektor 4 legacy browser app: `sektor4/`.
- Local development evidence: run `cargo test --offline --locked`, `cargo clippy --offline --locked --all-targets -- -D warnings`, and `verification/creusot/check.sh --test-only`; these do not replace the Bevy/Creusot CI gates.

---

**End prompt.** First action in the coordinating chat: inspect this branch’s PR and PR #25/#27, then decide which client implementation survives.
