# Writer gate

The gate Silica's writer is held to: **a note survives a session of edits,
undo and saves byte-identically** — its byte order mark, its line endings, its
trailing newline or the lack of one, every combining mark and joined emoji.
The vault folder is the only source of truth, so the writer may not change one
byte the person did not type.

> [!warning] What this gate proves, and what it does not
> The gate proves the *mechanics*: load, edit, undo, save across every byte
> shape the fixtures carry, plus byte-identical writes of every config file,
> canvas and base the repository holds. It does not prove the *week*: a
> person's real vault, written by both Obsidian and Silica over days, is the
> stronger evidence and it is not run here. Point
> `SILICA_ROUNDTRIP_VAULT` at such a vault and the gate walks it too.

## How to run it

```
cargo test -p silica-text --test writer_roundtrip
```

Add a real vault — the strongest form — with:

```
SILICA_ROUNDTRIP_VAULT=/path/to/vault cargo test -p silica-text --test writer_roundtrip
```

The test binary asserts invariants after every step of every session (the
line index matches the text, every cursor is on a grapheme boundary, what a
save writes reads back as the text in hand), and any byte difference between
the original file and the post-undo save fails the run with the note named.

## What the gate covers

| Part | What it is | Notes |
| --- | --- | --- |
| Corpus notes | 1,009 notes Obsidian itself rendered ([[Specification]]'s corpus) | every run |
| Demo vault | the committed field guide at `docs/silica-demo` — 28 notes with embeds, 3 canvases, 3 bases, its own `.obsidian` | every run |
| Fixture vault | 8 notes of the shapes people actually carry: a BOM on CRLF and on LF, no final newline, mixed endings in one note, combining marks, joined emoji, hand-written YAML (single quotes, flow lists, nested maps, `2.50`, a spaced key), links to missing files, a block id, a footnote, a callout | every run |
| Config files | `app.json`, `appearance.json`, `core-plugins.json`, `community-plugins.json`, `graph.json`, `hotkeys.json`, the rest of the sets — read and written back byte-identically | corpus + demo + a real vault's `.obsidian` when named |
| Canvases and bases | every `.canvas` and `.base` in the walked vaults, written back byte-identically | every run |
| Real vault | whatever `SILICA_ROUNDTRIP_VAULT` names — its notes and its whole `.obsidian` set | when asked |

## Runs

- **2026-12-21** — 16/16 gate tests green on Legion5: 1,009 corpus notes + the
  demo vault + the fixture vault + both committed `.obsidian` sets, canvases
  and bases.
- **2026-12-21** — 16/16 over a real vault (`SILICA_ROUNDTRIP_VAULT` set to
  the live Silica vault, 2,092 notes), same machine. The first walk failed
  one harness assertion, not a write: a cursor placed inside the previous
  cursor's fresh insert does not type separately (the floor rule in
  `edit_all`), and the test had assumed one insert per cursor. The
  assertion now states what the editor guarantees — at least one insert, at
  most one per cursor — and the byte-identity check carries the gate.
