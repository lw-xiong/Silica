---
type: feature
---

Right-to-left text engine: `silica-text::bidi` (direction from the first strong character, row breaking, visual caret mapping; `unicode-bidi` 0.3) ported from Scoria, and `crates/silica/src/rtl.rs` (`RtlRows` for editor lines, `RtlText` for reading paragraphs, with hit-tested caret/link/selection geometry).

The modules compile and were not yet wired into the editor or reading view.
