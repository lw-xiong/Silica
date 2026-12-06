---
title: The demo vault
description: A geology field guide that ships with the repository — eight volcanoes, eight rocks, three field notes, a canvas, two bases and real media — as the place to try Silica's features before pointing it at your own vault.
---

# The demo vault

`docs/silica-demo` in the repository is a small geology field guide: eight volcano notes,
eight rock notes, three dated field notes, a rock-cycle canvas, two Bases, a template,
photographs, a chart, and a PDF field card. Fifty-two files with a real configuration —
frontmatter properties, tags, aliases, and a `core-plugins.json` that switches most of
the app on.

It exists so you can try Silica on something that is not your notes. Nothing in it is
precious, every feature it demonstrates is one the manual documents, and you can delete it
afterwards without a second thought.

## Opening it

From a checkout of the repository:

```shell
cargo run --release -p silica -- docs/silica-demo
```

or point a built binary at the folder directly. It opens exactly as your own vault would:
read, indexed, nothing written until you change something.

## A guided tour

| Start here | What it shows |
|---|---|
| The **Volcanoes** folder | Typed properties in the Files list and the reading view — `type`, `landform`, `height_m`, `status`, coordinates — editable in place, and the [panes](/docs/app/panes/) filling from them |
| **Mount Etna** | Aliases, nested tags (`volcano/stratovolcano`, `place/sicily`), an embedded photograph, and a backlink that resolves because the field notes link to it |
| **Rocks / Obsidian** | The same shape on the other side of the vault, so the graph has two clusters and the links between them |
| **Field notes / 2026-06-02 Etna lapilli sampling** | A daily-note series with a template, a task list, and a table — open one, then run the template on a new note to see what `{{date}}` and the table skeleton fill in |
| **Rock cycle.canvas** | Twelve nodes and eleven edges: a [canvas](/docs/app/canvas/) you can pan, zoom, edit and save back |
| **Volcanoes.base** and **Rocks.base** | Two [Bases](/docs/reference/bases/): a table grouped by `status` and sorted by height, and the same shape over the rocks |
| **Media / Field card.pdf** | A PDF that opens in the [viewer](/docs/app/pdfs-and-media/), full-text indexed and linked by page |
| **Media / tas-diagram.svg** | An embed that renders inline; the photographs show the guarded remote path working over a local file |
| **Templates / Field note.md** | What `bases:insert` and the note composer fill a new note with |

Then do the thing that matters: **write.** Edit a property in the table view, rename a
note and watch the links follow it, drag a folder, delete something and watch the trash,
and save a canvas. The [round-trip](/docs/from-obsidian/) argument — that a vault you edit
in Silica and in Obsidian stays byte-identical — is best believed after you have seen it
on a vault you would not mind losing.

## What it is not

It is not a test suite, and it is not the conformance corpus — that is
`crates/silica-markdown/tests/corpus`, a generated vault of a thousand notes with
recorded output. The demo vault is for people; the corpus is for the parser.

## Next

- [Open a vault](/docs/open-a-vault/): what happens on first launch.
- [Coming from Obsidian](/docs/from-obsidian/): what carries over, and how to try safely.
