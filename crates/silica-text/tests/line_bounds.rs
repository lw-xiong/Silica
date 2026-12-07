//! The line model's boundary: what a line index at or past the last line
//! does, and what an empty line range does.
//!
//! Both of these used to abort the process. `TextBuffer::line_range`
//! indexed `line_starts[line]` unchecked, so `clamp_col` — the function
//! whose whole job is clamping — panicked on the line it was asked to
//! clamp a column on; and `format::paragraph_span` subtracted one from an
//! empty range's end before looking anything up. The view reaches both
//! from geometry it measured itself, so a stale layout after a reload or an
//! edit was enough.

use silica_text::format;
use silica_text::TextBuffer;

/// Issue #55, verbatim: three lines, so line 3 is the line count.
fn three_lines() -> TextBuffer {
    TextBuffer::from_file("a\nb\n")
}

#[test]
fn a_line_past_the_end_reads_as_the_last_line() {
    let buf = three_lines();
    assert_eq!(buf.line_count(), 3);
    // * The last line of "a\nb\n" is the empty one after the final newline.
    assert_eq!(buf.line_text(99), "");
    assert_eq!(buf.line_range(99), 4..4);
    // * Exactly the line count is past the end too.
    assert_eq!(buf.line_text(3), "");
    assert_eq!(buf.line_range(3), 4..4);
    // * A real line is unchanged.
    assert_eq!(buf.line_text(1), "b");
    assert_eq!(buf.line_range(1), 2..3);
}

#[test]
fn clamp_col_clamps_the_line_as_well_as_the_column() {
    let buf = three_lines();
    assert_eq!(buf.clamp_col(99, 0), 0);
    assert_eq!(buf.clamp_col(2, 0), 0);
    // * A column beyond the line still stops at its end, and the line
    //   clamped to the last one does not change that.
    assert_eq!(buf.clamp_col(1, 99), 1);
    assert_eq!(buf.clamp_col(99, 99), 0);
}

#[test]
fn an_empty_buffer_answers_a_line_lookup_with_an_empty_range() {
    let buf = TextBuffer::new();
    assert_eq!(buf.line_count(), 1);
    assert_eq!(buf.line_range(5), 0..0);
    assert_eq!(buf.line_text(5), "");
    assert_eq!(buf.clamp_col(5, 3), 0);
}

/// Issue #53, verbatim, with the two shapes the issue's table lists: an
/// empty range, and a start past the last line.
#[test]
fn paragraph_span_of_an_empty_line_range_is_empty() {
    let text = "ab\ncd\n";
    let starts = [0, 3, 6];
    assert_eq!(format::paragraph_span(text, &starts, 0..0), 0..0);
    assert_eq!(format::paragraph_span(text, &starts, 5..5), 0..0);
    assert_eq!(format::paragraph_span(text, &starts, 9..9), 0..0);
    // * A non-empty range still spans its paragraph.
    assert_eq!(format::paragraph_span(text, &starts, 0..1), 0..6);
}

/// A range whose start is past the last line spans the last line rather
/// than indexing out of the buffer. The last line's paragraph carries the
/// newline before it, as the doc comment says a block at the end of a file
/// does.
#[test]
fn paragraph_span_of_a_range_past_the_end_clamps() {
    let text = "ab\ncd\n";
    let starts = [0, 3, 6];
    assert_eq!(format::paragraph_span(text, &starts, 5..6), 5..6);
    assert_eq!(format::paragraph_span(text, &starts, 9..10), 5..6);
    assert_eq!(&text[format::paragraph_span(text, &starts, 5..6)], "\n");
}
