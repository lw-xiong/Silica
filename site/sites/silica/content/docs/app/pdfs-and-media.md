---
title: PDFs and media
description: The PDF viewer — toolbar, outline, find and full-text search, the #page= subpath — plus audio and video embeds, voice notes, remote images, math and Mermaid in the reading view.
---

# PDFs and media

## PDFs

A `.pdf` opens in its own viewer in the main area, the way Obsidian's does. It draws the
pages through a Rust renderer — there is no PDF plugin and no browser engine behind it.

- **Toolbar** for page navigation and zoom, with the page count.
- **Sidebar** with the document's outline, when the PDF carries one.
- **Find bar** over the page's text, and the document is full-text search indexed, so a
  PDF's words are reachable from the vault search like a note's are.
- **`#page=`** works in links: `[[manual.pdf#page=42]]` opens the document on page 42.

PDFs also embed in a note with `![[manual.pdf]]`, drawn as a page.

## Audio and video

An audio or video file dropped in the vault embeds in the reading view and plays there:
`![[recording.mp3]]` draws a player, `![[clip.mp4]]` draws a video surface with the usual
controls, and the player bar carries skip-back and skip-forward. Sound is optional the
way a missing dependency is: without ffmpeg to decode the audio track, or without an output
device, the video still plays silently.

## Voice notes

The **audio-recorder** is one of Silica's native plugins. Run it from the palette —
`audio-recorder:start` begins a recording from the microphone, `audio-recorder:stop` ends
it — or use `silica:voice-note` to record straight into a note. Each recording is a `.wav`
written to `.obsidian/attachments/recording-<timestamp>.wav`, so it embeds in a note like
any other file and lives where the rest of your attachments do.

## Remote images

An image whose URL points off the machine loads over HTTP and renders inline in the reading
view. The fetch walks a guarded network boundary: a validated destination, a pinned
resolution, a revalidated redirect per hop, a size cap, and a refusal to follow embedded
credentials or well-known ports below 1024. An image that cannot be fetched says so rather
than drawing a broken frame.

## Math and Mermaid

`$x$` and `$$x$$` typeset inline in reading view and Live Preview through a KaTeX-compatible
engine, and a fenced `mermaid` block draws its diagram through a pure-Rust engine. Neither
needs a script from a CDN; both are in the binary. What the math engine does not cover is
listed under [what differs from Obsidian](/docs/reference/differences/).
