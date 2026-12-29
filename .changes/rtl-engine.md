---
type: feature
---

Right-to-left text in the editor. `silica-text::bidi` decides each line's direction from its first strong character (carrying the nearest line above's, else `rightToLeft`); lines that run right to left are shaped by `crates/silica/src/rtl.rs` (`RtlRows`): rows break in logical order, each row is shaped and right-aligned, and the caret, clicks and selection go through `VisualRow`. Code-block lines stay left to right. `RtlText` for reading-view paragraphs is in the module and not wired yet.
