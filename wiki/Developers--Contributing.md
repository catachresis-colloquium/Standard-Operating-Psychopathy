<!-- berrywiki
id: 019c0000-0000-7000-8000-000000000010
parent: 019c0000-0000-7000-8000-000000000007
position: 90
kind: page
tags:
  - developers
  - contributing
archived: false
-->
# Contributing

## Before changing behaviour

Tooling: Rust core (with Creusot verification), Elixir/OTP session ordering, and Bun 1.3.14/`bunx` for JavaScript. Do not add npm/npx or Deno workflows; there is no Haskell or ReScript in this repository. Licence: code MPL-2.0, documents CC-BY-SA-4.0, joint work by Joshua Jewell (lead) and Jonathan Jewell (in reserve); add matching SPDX identifiers where the format allows.

Identify which authority owns the change: Rust rules, OTP session ordering,
renderer release, Sektor 4 simulation, or documentation. Do not move a rule
into a renderer or session layer merely because it is convenient there.

State plainly whether a feature is implemented, a preview/rehearsal, planned,
or only a design proposal. This matters especially for Bevy, Elixir/OTP,
network play, persistence and proof claims.

## Tests and evidence

Add or update the narrowest test that reaches the choice being changed. For
privacy/release changes, include a negative case showing what the other seat
must not learn. For save/import changes, treat files as untrusted and bound
their size/shape before use.

Run the relevant routes in [Building and Testing](Developers--Building-and-Testing)
and record any route you could not run.

## Security-sensitive changes

Never log bearer links, seat handles or private journal contents. Avoid shell
`eval` and string-built commands; pass arguments as arguments. Keep local
servers loopback-bound unless a reviewed design explicitly changes that.

## Editing this wiki

Pages live in `wiki/` in BerryWiki format: ordinary Markdown preceded by a
hidden `<!-- berrywiki ... -->` metadata block. Keep ids unique, parents
correct, tags meaningful and `_Sidebar.md` in step. The proposed CI check
(below) needs a maintainer with workflow permission to add it as
`.github/workflows/wiki.yml`; it was not included in the initial wiki PR
because the GitHub integration used to create that PR could not write workflow
files.

```yaml
name: wiki
on: [push, pull_request]
permissions:
  contents: read
jobs:
  check:
    name: BerryWiki structure check
    runs-on: ubuntu-latest
    timeout-minutes: 20
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - uses: metadatastician/berrywiki@0a8cb34d6211414dd0189bdc31c11f8b097a9005
        with:
          path: wiki
          strict: 'true'
```

Link to repository files
for detailed or fast-moving facts rather than copying them into multiple
places. Do not publish directly to the GitHub Wiki without maintainer
approval; review wiki changes through the repository like other files.
