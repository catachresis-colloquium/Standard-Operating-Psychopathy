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

### Important coordination: related PRs have since merged

GitHub's current state when PR #28 was opened (12 Dec 2026):

- [PR #25 — Add playable Bevy ward cutaway for one local seat](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/pull/25) is **merged**. Its `crates/sop-cutaway/` Bevy app is now in `main`; compare it directly with this branch's `clients/ward-bevy/` before retaining a second client. Its historical `ward` CI failure is not evidence about the current merged tree; inspect current checks.
- [PR #26 — Add native parish map, two-way gate and local scout saves](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/pull/26) is **merged**. It is adjacent M4 work, not the Ward renderer.
- [PR #27 — Add a handover for the session](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/pull/27) is **merged**. It contains `docs/handover-2026-12-12.md`; read it for prior context, but do not repeat any pre-correction direction that conflicts with the user's explicit Rust/Bevy choice.
- This work is [PR #28](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/pull/28), currently open. GitHub reports it as not mergeable due to conflicts with `main`. A local merge attempt confirmed conflicts in `README.md`, the ward console host/tests, `docs/design-journal.md`, `docs/rendering.md`, `docs/ultraplan.md`, and `verification/README.md`; that merge was aborted to avoid silently resolving concurrent changes.

This branch adds a **second candidate Bevy client** under `clients/ward-bevy/`. That overlap is intentional context for review, not a request to keep two clients. Compare it with the merged `crates/sop-cutaway/` and select one implementation. The merged client has a committed lockfile; this branch’s Bevy app was **not locally compiled**. Prefer the stronger, verifiable path rather than preserving redundant crates for their own sake.

### What this branch contains

This branch's last pre-task commit is `8012e43` (the old PR #16 merge); the user-provided branch base is `9e4f85223be9ec150761891614e3e0434d0fb969`. This branch has **not** been merged with current `origin/main`; it conflicts with changes merged to `main` via PRs #25–#27. PR #28 is open for coordination, but GitHub currently marks it as not mergeable.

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

1. Inspect the current head and conflict details of [PR #28](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy/pull/28), and verify the merged state/content of PR #25/#26/#27 against current `main`. Do not merge or close another PR without explicit direction.
2. Compare `clients/ward-bevy/` with the now-merged `crates/sop-cutaway/`. Select one Rust/Bevy implementation; avoid maintaining two equivalent applications. Check current CI for the selected client; do not rely on PR #25's historical `ward` result.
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

**End prompt.** First action in the coordinating chat: inspect PR #28's merge conflict, compare this branch with the already-merged PR #25 client in `main`, and decide which implementation survives.
