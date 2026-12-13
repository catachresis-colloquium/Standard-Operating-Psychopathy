# Contributing

Work on a branch and open a pull request; do not push directly to `main`.

## Tooling

- Use Bun/`bunx` for JavaScript tooling. Do not add `npm`/`npx` workflows.
- Keep the existing Rust core, Elixir multiplayer and browser-prototype
  boundaries explicit. Flag shared world/state/save decisions instead of
  inventing another save format.
- Do not modify a failing test merely to make it appear to pass.

## Changes

- Keep each pull request to one coherent slice.
- State what is verified, inferred and unverified in the pull-request body.
- Treat save files and imported data as untrusted: bound size before parsing,
  validate before committing state, escape HTML interpolations and allowlist
  enumerated values.
- Do not commit secrets or real player data.
- Licence: code MPL-2.0, documents CC-BY-SA-4.0; see `LICENSE` and
  `LICENSES/`. The project is recorded as a joint work by Joshua Jewell
  (taking the lead) and Jonathan Jewell (in reserve). Add the matching
  SPDX identifier to new files where the file format allows it.

## Design boundaries

Ward 4 is the current lived-in slice. Ward 2 is the separate day-case/records
outpost, Ward 3 is Ward 4's locked mirror, Ward 1's location is deliberately
missing, and Saint Leonard's NoBlock is a separate small prison slice.
