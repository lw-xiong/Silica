//! The one Markdown parser and what feeds on it: the reading view's HTML
//! renderer and the metadata cache's per-note index.

mod common;

use common::{BATCH, LONG_NOTE};
use divan::{black_box, Bencher};

fn main() {
    divan::main();
}

/// `silica_markdown::parse` over every note of the batch.
#[divan::bench]
fn parse_notes(bencher: Bencher) {
    let notes = &BATCH.notes;
    bencher.bench(|| {
        for n in notes {
            black_box(silica_markdown::parse(black_box(&n.body)));
        }
    });
}

/// A full reparse of one long note, what the editor does after an edit.
#[divan::bench]
fn parse_long_note(bencher: Bencher) {
    let src = LONG_NOTE.as_str();
    bencher.bench(|| black_box(silica_markdown::parse(black_box(src))));
}

/// `render_html` over every note of the batch, already parsed.
#[divan::bench]
fn render_html_notes(bencher: Bencher) {
    let docs: Vec<_> = BATCH
        .notes
        .iter()
        .map(|n| silica_markdown::parse(&n.body))
        .collect();
    bencher.bench(|| {
        for d in &docs {
            black_box(silica_markdown::render_html(black_box(d)));
        }
    });
}

/// `index_markdown` over every note of the batch: parse plus the links,
/// embeds, tags, headings, blocks and frontmatter the cache keeps.
#[divan::bench]
fn index_notes(bencher: Bencher) {
    let notes = &BATCH.notes;
    bencher.bench(|| {
        for n in notes {
            black_box(silica_cache::index_markdown(black_box(&n.body)));
        }
    });
}
