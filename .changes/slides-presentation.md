### feat(slides): the Slides core plugin — `slides:start` presents the note

- The `slides` core plugin registered its id and command but drew nothing; `slides:start` now opens the active note as a presentation over the whole window: the reading view's model cut at top-level `---` breaks, each slide on a 960 × 700 stage scaled to the window (96%), rendered by the reading-view renderer with the slide's body size and the slide colours/dark ground.
- Keys: right/space/pagedown/down/`n`/`l` next, left/pageup/up/`p`/`h` previous, Home/End first/last, `f` fullscreen, `b`/`.` blackout overlay (next key restores), Escape or the close button exits and hands focus back. Nothing is written; the control socket's `state` carries `slides {path, slide, slides, paused}`.
- Ported from MIT Scoria's Slides view, adapted to Silica's renderer (no separate slide metrics; arrows use `arrow-left`/`arrow-right`).
