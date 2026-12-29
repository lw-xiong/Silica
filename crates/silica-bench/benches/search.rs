//! Vault search and the quick switcher: query parsing, the term index that
//! pre-filters candidates, the matcher over note content, and fuzzy matching
//! of file names.

mod common;

use common::{BATCH, LARGE};
use divan::{black_box, Bencher};
use silica_cache::index::TermIndex;
use silica_cache::CachedMetadata;
use silica_search::{fuzzy_match, Search, SearchFile};

fn main() {
    divan::main();
}

/// A plain word, a phrase, a field with a group and a negation, and a regex.
const QUERIES: &[&str] = &[
    "graph",
    "\"vault note\"",
    "path:Projects (cache OR index) -plugin",
    r"/\[\[[^\]]*#/",
];

/// `Search::new`: parsing and compiling a query.
#[divan::bench(args = QUERIES)]
fn parse_query(query: &str) -> Search {
    Search::new(black_box(query)).unwrap()
}

/// `Search::matches` over every note of the batch, the term index left out.
#[divan::bench(args = QUERIES)]
fn match_notes(bencher: Bencher, query: &str) {
    let search = Search::new(query).unwrap();
    let metas: Vec<CachedMetadata> = BATCH
        .notes
        .iter()
        .map(|n| silica_cache::index_markdown(&n.body))
        .collect();
    bencher.bench(|| {
        let mut hits = 0usize;
        for (n, meta) in BATCH.notes.iter().zip(&metas) {
            let file = SearchFile {
                path: &n.path,
                content: &n.body,
                tags: &[],
                frontmatter: meta.frontmatter.as_ref(),
                blocks: &[],
                sections: &[],
                tasks: &[],
                pages: &[],
            };
            if search.matches(black_box(&file)).is_some() {
                hits += 1;
            }
        }
        hits
    });
}

/// `TermIndex::insert_file` for every note of the batch.
#[divan::bench]
fn build_term_index(bencher: Bencher) {
    bencher.bench(|| {
        let mut index = TermIndex::new();
        for n in &BATCH.notes {
            index.insert_file(black_box(&n.path), black_box(&n.body));
        }
        index
    });
}

/// `TermIndex::candidates` for one and for two terms.
#[divan::bench(args = [&["graph"][..], &["vault", "cache"][..]])]
fn term_index_candidates(bencher: Bencher, terms: &[&str]) {
    let mut index = TermIndex::new();
    for n in &BATCH.notes {
        index.insert_file(&n.path, &n.body);
    }
    bencher.bench(|| index.candidates(black_box(terms)));
}

/// The quick switcher: `fuzzy_match` of a typed query against every file
/// path of the large vault.
#[divan::bench(args = ["idx", "proj cache", "daily 2021"])]
fn fuzzy_match_paths(bencher: Bencher, query: &str) {
    let paths: Vec<String> = LARGE.paths().collect();
    bencher.bench(|| {
        paths
            .iter()
            .filter_map(|p| fuzzy_match(black_box(query), p))
            .count()
    });
}
