# Ward session protocol v1

The optional local OTP rehearsal already uses a private stdin/stdout port.
This contract applies whenever Ward opens that port. It adds no dependency
to playing the console game. A network service would need a separate design.

## Identity and delivery

One supervised GenServer owns one live session, its fixed opening flags,
two distinct reference keys and a private reverse-order journal. The trusted
lobby distributes one (pid, key) capability per resident. Only the server
maps those keys to Margaret (`m`) or Dennis (`d`). Unknown keys are refused
before I/O. Closing requires both distinct handles for the same session.
There is no spectator, caller-selected identity or session ID on the wire.
A new port generation belongs to the same session only after successful
recovery. The local VM, lobby and worker executable are trusted.

## Bytes and compatibility

Each direction uses a two-byte unsigned big-endian byte count, then the
payload. One request is outstanding at a time. Requests over 64 bytes or
truncated frames terminate the worker. Clean EOF ends it normally.
Requests use literal single ASCII spaces, no trailing newline.

| Request | Success | Meaning |
| --- | --- | --- |
| `seat` | `V` + page | Fresh view |
| `seat n word` | `A` + page | Accepted once and journalled |
| `seat n word` | `R` + page | Exact latest retry, fresh page, no append |

`n` is canonical decimal 1 through 4294967295. No wrap or leading zeros.
`word` is 1–16 lowercase ASCII letters. Rust owns the action dictionary
and game legality. A page is nonempty UTF-8, at most 65534 bytes, and
must be rendered from the requesting seat's current View. Never send a
journal, another seat's private page or a global sequence number.
The sole refusal is exactly `X`, with no details or state change.
Ward maps it and local validation failures to `{:error, :unavailable}`.

v1 names the existing canonical format out of band. Deploy matching
worker and server builds together. The startup Margaret view probes
liveness only. There is no version negotiation or downgrade. Text may
change within the page contract. Changes to framing, allowed encodings,
tags, seat semantics, ordering, privacy or replay require a new major
contract, separate fixtures and explicit worker selection before use.
Keep a live session on the same rules and opening throughout recovery.
Previously tolerated extra spaces and zero padding now fail closed.

## State and faults

Each seat starts at zero. Only its next legal action advances that cursor.
Only the latest accepted number with the identical word retries, even
after the other seat acts. Gaps, older numbers, conflicts and illegal
actions consume nothing. GenServer serialisation gives accepted writes
one private total order. Reads, retries and refusals leave it intact.

A wrong tag for the operation, malformed reply, port loss or worker timeout
(2 seconds per exchange) invalidates the generation. On ambiguous delivery
Ward returns worker_unavailable and retains only acknowledged writes.
Before serving again it probes a fresh process, replays oldest first,
requires A for every entry and discards replay pages. Failed recovery
publishes nothing. Late replies from old ports are ignored. A caller that
lost its own response retries the same number and word. Session or VM
death loses the in-memory journal.

## Evidence and limits

Run from the repository root with Idris 2 0.8.0 with Node.js for trace execution, Rust 1.85+ and Elixir 1.18 / OTP 27.

```sh
verification/session/check.sh
cargo test --locked --offline
cargo build --locked --offline
(cd server && mix test --warnings-as-errors)
```

[Main.idr](Main.idr) indexes replies by seat and operation and computes
both cursors. The check rejects drift between its output and [v1.tsv](v1.tsv).
Each row gives the expected tag, a tab and a request in one default session.
Invalid numbers are negative probes. Ward can reject them before sending.
The Rust worker test checks framed bytes, rendered views and unchanged
state. The ExUnit protocol test uses real handles and the Rust executable,
checks each journal transition and forces recovery. Session tests cover
foreign keys, disagreements between private views, bad replay and races.

These are finite conformance tests. Legality is a scenario input, pages
are abstract, and each model run represents one session. Idris does not
verify the codecs, capability issuance, page contents, concurrency,
fault recovery or either runtime. OTP checks reply shape and UTF-8 but
trusts Rust for page ownership and content. No claim of noninterference,
durability, hostile-worker isolation or exhaustive implementation proof.
