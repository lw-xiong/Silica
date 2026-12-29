//! Link resolution: building the resolver over a vault's paths and resolving
//! every link and embed of the notes against it.

mod common;

use common::{BATCH_NOTES, LARGE};
use divan::{black_box, Bencher};
use silica_cache::LinkResolver;

/// Notes of the large vault whose links are resolved.
const LINK_SOURCES: usize = BATCH_NOTES;

fn main() {
    divan::main();
}

/// `LinkResolver::new` over every path of the large vault.
#[divan::bench]
fn build_resolver(bencher: Bencher) {
    let paths: Vec<String> = LARGE.paths().collect();
    bencher.bench(|| black_box(LinkResolver::new(paths.iter().map(String::as_str))));
}

/// Every link and embed of the first notes of the large vault, resolved
/// against it: what the index does after it reads the notes.
#[divan::bench]
fn resolve_links(bencher: Bencher) {
    let resolver = LinkResolver::new(LARGE.paths());
    let links: Vec<(String, &str)> = LARGE
        .notes
        .iter()
        .take(LINK_SOURCES)
        .flat_map(|note| {
            let meta = silica_cache::index_markdown(&note.body);
            meta.links
                .into_iter()
                .chain(meta.embeds)
                .map(|l| (l.link, note.path.as_str()))
                .collect::<Vec<_>>()
        })
        .collect();
    bencher.bench(|| {
        let mut resolved = 0usize;
        for (link, source) in &links {
            if resolver.resolve(black_box(link), source).is_some() {
                resolved += 1;
            }
        }
        resolved
    });
}
