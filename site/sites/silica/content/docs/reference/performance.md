---
title: Performance
description: Measured numbers for Silica — measured on a Legion5 (CachyOS, Ryzen 5 4600H, 12 threads) against a 20,000-note vault and a 50,000-line note: 395 ms cold index, ~1 ms search, 95 ms parse, 2.29 s export, 213 ms edit-to-decoration.
---

# Performance

Silica is a native application, and the reason to be one is that the numbers are
different. This page is the measurements, with the method, rather than adjectives.

Reference machine: a Lenovo Legion 5 — CachyOS, AMD Ryzen 5 4600H, 12 threads, GPU
rendering under Wayland. Your numbers will differ; the shape of them should not.

## Indexing a vault

The gate the project set itself: a 20,000-note vault indexed cold in under two seconds.

Measured on a synthetic vault from `silica-bench generate` — 20,000 notes, 2,000
attachments, 87 MB on disk — with the thread pool on:

| Run | Scan | Read | Index | Resolve | Total |
|---|---|---|---|---|---|
| Cold | 152 ms | 77 ms | 93 ms | 73 ms | **395 ms** |
| Warm (best of 3) | 101 ms | 13 ms | 82 ms | 69 ms | **265 ms** |

The four stages are: walking the folder, reading the files, parsing and indexing each note,
and resolving every link in the vault against every file.

What the table says:

- **The gate passes with room to spare.** 395 ms cold against a 2.00 s budget, on an
  ordinary laptop rather than a workstation, is the number that matters.
- **Parsing is not the bottleneck.** The index is built from the full parser tree, not a
  line scanner, and the whole 20,000-note parse averaged **95 ms** across runs — about
  5 µs a note.
- **Resolution is link-bound.** The synthetic vault carries 191,558 links; resolving them
  costs the 73 ms in the table, and it grows with your graph, not with your prose.

### Reproducing it

```shell
cargo run --release -p silica-bench -- generate /tmp/vault
cargo run --release -p silica-bench -- index /tmp/vault --runs 3
```

## Search

The term index narrows candidates before the matcher runs, so the cost tracks the number
of hits, not the size of the vault:

| Query | Hits | Time |
|---|---|---|
| A term matching a handful of notes | ~0 | **~1 ms** |
| A term matching 18,462 of the 20,000 notes | 18,462 | **~200 ms** |

The first row is what typing in the search box costs. The second is the pathological
case — a term in a fifth of your vault — and it is still inside a frame's patience because
the match itself is parallel over the candidate set.

```shell
cargo run --release -p silica-bench -- search /tmp/vault "note" --runs 3
```

## Exporting a vault as a site

`silica:export-site` renders every note to HTML through the same parser:

| Vault | Time | Throughput |
|---|---|---|
| 20,000 notes | **2.29 s** | **8,746 notes/sec** |

```shell
cargo run --release -p silica-bench -- export /tmp/vault /tmp/out
```

## The editor

The gate: a 50,000-line note that scrolls and types inside a frame budget.

Measured on a generated note of **49,979 lines**, 4,266 KB and 246,590 decorated spans —
far denser in syntax than real prose — in Source mode with soft wrap on, driven through
600 self-directed edit, selection, undo and navigation steps:

| Measure | Result |
|---|---|
| Wall time for 600 steps | 8.8 s |
| Frames painted | 222 |
| Shaping the visible lines, per frame | **1.43 ms** mean, 8.74 ms max |
| Full reparse plus decoration pass (background) | 241 ms mean, 585 ms max |
| Edit to refreshed decorations | 214 ms |

What the table says:

- **The frame path is the gate, and it passes by a wide margin.** Only the visible lines
  are ever shaped — every shaping input is cached and the cache is dropped only when the
  data it was shaped from is replaced — so scrolling and typing cost the same in a
  50,000-line note as in a short one.
- **Decoration latency scales with note length**, because the whole note is reparsed
  after each edit: 214 ms on this note, and a real 50,000-line note of ordinary prose is
  about half its span count. Typing never waits for it, because the parse runs on a
  background thread, one in flight and one queued, and the new decorations swap in when
  ready.
- **Incremental reparse** of just the edited block is the planned follow-up — the editor
  already tracks the dirty byte ranges for it — and is what would bring that 214 ms down.

The debug status bar carries the parse, span and shaping numbers while you edit, so you
can see this on your own note rather than taking the table's word for it.

### Reproducing it

```shell
cargo run --release -p silica -- docs/silica --synthetic 50000
cargo run --release -p silica -- docs/silica --synthetic 50000 --stress
```

> **Warning** Use a scratch vault: `--stress` writes.

## Why large notes are cheap

Two decisions do most of the work:

**The scroll position is a line plus an offset into it**, not an absolute pixel. With soft
wrap, knowing the pixel position of line 40,000 would mean measuring the wrapped height of
every line before it. Anchoring to a line instead means wrapped-row heights are only
measured near the viewport, so Page Up, Page Down, revealing the cursor and clamping at the
end of the note all walk rows from that anchor, and no operation needs a full layout pass.

**The reading view lays out one item per top-level block, lazily measured.** Only the
blocks on screen are laid out, which is why a long note opens immediately.

## Memory

Memory follows the vault, not the note. The metadata cache holds every note's links,
embeds, tags, headings, sections, list items, blocks and frontmatter, plus the
resolved-link graph in both directions. Note *text* is held for search. There is no
separate database, so this is the whole cost.

## A caveat on the GPU

GPUI renders on the GPU, and the numbers above are all from the reference Linux machine.
The Windows and macOS builds do run on real hardware, but they have not been profiled
there, so their frame timings are unrecorded rather than slow.

## Next

- [How Silica works](/docs/reference/architecture/): why it is built this way.
- [Troubleshooting](/docs/reference/troubleshooting/)
