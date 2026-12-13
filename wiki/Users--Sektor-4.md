<!-- berrywiki
id: 019c0000-0000-7000-8000-000000000004
parent: 019c0000-0000-7000-8000-000000000002
position: 30
kind: page
tags:
  - users
  - sektor-4
archived: false
-->
# Sektor 4

Sektor 4 is the German-language browser bunker-management prototype in
`sektor4/`. It is related project material, but it is not the St Gabriel's
ward rules and does not read a ward session or journal.

From the repository root, with Bun 1.3.14:

```sh
bun run serve
```

Open `http://127.0.0.1:8000/sektor4/` and click **Schicht beginnen**. The
server binds to loopback. Stop it with Ctrl+C.

Common controls: Space pauses; X then click dirt marks excavation; V switches
to wiring view; Q places a Luftschleuse on the ceiling row; F places a
Funkturm; E toggles a selected device; F5 saves; M toggles audio; Esc cancels
placement. Progress uses localStorage autosave/manual save plus JSON
export/import.

The full device table, systems and tuning notes are in the
[repository README](https://github.com/catachresis-colloquium/Standard-Operating-Psychopathy#sektor-4--browser-prototype).
