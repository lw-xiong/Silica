---
type: feature
---

Right-to-left text. `silica-text::bidi` decides each line's direction from its first strong character (carrying the nearest line above's, else `rightToLeft`). The editor shapes lines that run right to left through `crates/silica/src/rtl.rs` (`RtlRows`): rows break in logical order, each row is shaped and right-aligned, and the caret, clicks, selection and links go through `VisualRow`; code-block lines stay left to right. The reading view renders a right-to-left `RichText` with `RtlText`, which lays out its rows right-aligned, washes run backgrounds and selection from the rows, and hit-tests links through `RtlLayout`.
