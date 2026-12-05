---
title: The right dock's own tabs
description: The dock tabs beyond Obsidian's five panes — the graph, calendar and local graph, Footnotes, File recovery, the Task inbox, Flashcards on SM-2, and the AI chat against a local model server.
---

# The right dock's own tabs

The right dock holds Obsidian's five panes — [Backlinks, Outgoing links, Tags, All
properties, Outline](/docs/app/panes/) — and, beside them, the tabs Silica adds itself.
Which of them are visible follows your vault's `core-plugins.json`, the same way Obsidian's
own panes do.

## Graph, Local graph and Calendar

- **Graph** is the same view the ribbon opens full screen, kept beside the note. The graph
  view itself is documented under [the graph view](/docs/app/graph/).
- **Local graph** puts the open note at the centre with the notes one hop out — the pane
  Obsidian keeps beside its graph view.
- **Calendar** is a month grid that opens the daily note for whichever day you click.

## Footnotes

One row per footnote of the active note, numbered in the order the sections reference
them. A row reveals the line its definition sits on.

## File recovery

Every snapshot Silica has taken of every note — one per save, the last thirty per note,
under `.obsidian/.silica-versions/` — with a way to restore one. This is Silica's own
pane, not an Obsidian core plugin: the snapshots are what makes an accidental save
undoable, and they are per note rather than a vault-wide history. `file-recovery:open`
brings the tab up, `silica:file-recovery` recovers the open note from a snapshot, and
`silica:file-recovery-restore` restores the chosen one.

## Task inbox

Every `- [ ]` and `- [x]` in the vault in one pane, with the note and the line each task
sits on. Clicking a row opens the note with the caret on that task's line, and the arrow
keys and Enter reach a row without the pointer. The scan reads the vault's in-memory note
texts on a background thread, with a progress count and a cancel when the pane closes, and
it re-scans only the notes that changed while it was open.

## Flashcards

Every `#flashcard` block in the vault, reviewed on an SM-2 schedule: a card you answer
well comes back further out, and one you miss comes back sooner. The schedule is stored
per card at `<vault>/.silica-flashcards.json`, so a review survives a restart and a moved
vault, and nothing about it is written back into your notes.

## AI chat

Questions about your notes, answered by a model server you point it at — an
OpenAI-compatible endpoint, defaulting to `http://127.0.0.1:8080/v1` with model
`qwen3.6-35b-a3b-code`. Configure it per send with the environment:

| Variable | What it sets |
|---|---|
| `SILICA_AI_URL` | The endpoint's base URL — a loopback `http://` or any `https://` |
| `SILICA_AI_MODEL` | The model name sent in the request |
| `SILICA_AI_KEY` | The bearer token, if the server wants one |
| `SILICA_AI_TIMEOUT_MS`, `SILICA_AI_MAX_BYTES` | The per-request budget |

When you ask with notes selected, their paths and text ride along as one system turn,
capped so a request cannot outgrow the server — the pane tells you how much of your
context it used. The key stays in memory for the session and is never logged or written
to disk; when nothing answers at the address, the tab shows the failure rather than
guessing.
