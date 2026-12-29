//! The editor's text model: typing into and undoing edits in a long note.

mod common;

use common::LONG_NOTE;
use divan::{black_box, Bencher};
use silica_text::{EditKind, TextBuffer};

fn main() {
    divan::main();
}

const TYPED: &str = "Typing a sentence one character at a time in the middle of a long note.";

/// A fresh buffer over the long note, with the cursor halfway through it.
fn buffer() -> TextBuffer {
    let mut buffer = TextBuffer::from_file(&LONG_NOTE);
    let mid = buffer.clamp_offset(buffer.len() / 2);
    let mid = buffer.next_char_boundary(mid);
    buffer.set_cursor(mid, None);
    buffer
}

/// Each character of a sentence typed at the cursor, one edit per keystroke.
#[divan::bench]
fn type_sentence(bencher: Bencher) {
    bencher.with_inputs(buffer).bench_local_refs(|buffer| {
        for c in TYPED.chars() {
            let mut s = [0u8; 4];
            let at = buffer.selection().end;
            buffer.edit(at..at, c.encode_utf8(&mut s), EditKind::Typing);
        }
        black_box(buffer.len())
    });
}

/// Undoing a typed sentence.
#[divan::bench]
fn undo_sentence(bencher: Bencher) {
    bencher
        .with_inputs(|| {
            let mut buffer = buffer();
            for word in TYPED.split_inclusive(' ') {
                let at = buffer.selection().end;
                buffer.edit(at..at, word, EditKind::Other);
            }
            buffer
        })
        .bench_local_refs(|buffer| while buffer.undo() {});
}

/// Loading a note from disk text: line endings, BOM and line index.
#[divan::bench]
fn load_note(bencher: Bencher) {
    let raw = LONG_NOTE.as_str();
    bencher.bench(|| TextBuffer::from_file(black_box(raw)));
}
