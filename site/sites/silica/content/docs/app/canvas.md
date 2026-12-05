---
title: The canvas view
description: A .canvas opens in the main area — pan, zoom, select, move, resize, card text, colors, edges, and saving back in Obsidian's own bytes.
---

# The canvas view

A `.canvas` file opens in the main area like any other note: double-click it in the Files
view, or run `canvas:new-file` to start an empty one beside the current folder. A canvas is
also embeddable — `![[board.canvas]]` in a note draws the board inline, read-only, with the
same scene the full view shows.

## Working on a board

| Gesture | What it does |
|---|---|
| Hold space and drag | Pan the viewport |
| Wheel | Zoom, centred on the pointer |
| Click a card | Select it; shift-click adds to the selection |
| Drag a card | Move it; with several selected, they move together |
| Drag a card's edge | Resize it |
| Press a card's connector dot and drag to another card | Draw an edge |
| Double-click a text card | Edit its text in place |
| Right-click | The card and edge menus |

The connector dots are Silica's own: Obsidian's connection points are invisible squares, and
a visible dot is easier to hit. Zoom has keys as well as palette entries —
`shift-1` fits the board, `shift-2` zooms to the selection — alongside
`silica:canvas-zoom-in`, `silica:canvas-zoom-out`, `silica:canvas-zoom-reset` and
`silica:canvas-zoom-fit`. `canvas:jump-to-group` selects the group a card belongs to.

Cards carry Obsidian's colors, and the color menu is how they are set. A card can hold text,
a link to a note, or an embed of a file, exactly as Obsidian writes them.

## Two commands worth knowing

- **`canvas:convert-to-file`** turns the selected text card into a note and embeds it: the
  note is named after the card's first line (`Untitled` when blank) and written beside the
  canvas. Obsidian asks for the name in a dialog first; Silica does not.
- **`canvas:export-as-image`** renders the board to a PNG —
  `canvas-export-<timestamp>.png` in the vault root — at twice the pixel size for print.

## Saving

The canvas saves itself in Obsidian's own bytes: the JSON Canvas 1.0 field set, nodes and
edges in array order, tab-indented, with the ids Obsidian assigned preserved rather than
regenerated. A board you save in Silica and one you save in Obsidian are the same file, so
you can move between the two without a conversion step. What Silica does not yet do is match
Obsidian's menus card for card — the right-click lists are Silica's own, and the operations
above are what they reach.

## What the format allows

The format itself is documented under [vault files and
formats](/docs/reference/formats/); the compatibility page records which fields and orders
Silica reads and writes.
