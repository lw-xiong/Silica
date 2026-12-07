//! Nesting depth: the parser must survive pathological input. These are
//! the shapes a hostile or generated note can arrive with — deep quotes,
//! footnote-definition runs, indented lists, callouts — and the property
//! is that parsing finishes and yields something, never a stack overflow.

#[test]
fn deep_nesting_parses_without_overflow() {
    for src in [
        (0..2000)
            .map(|i| format!("{}> x\n", "> ".repeat(i)))
            .collect::<String>(),
        "[^x]: ".repeat(2000),
        (0..2000)
            .map(|i| format!("{}- a\n", " ".repeat(i)))
            .collect::<String>(),
        (0..2000)
            .map(|i| format!("{}> [!note]+ t\n", "> ".repeat(i % 9)))
            .collect::<String>(),
    ] {
        let doc = silica_markdown::parse(&src);
        assert!(!doc.blocks.is_empty());
    }
}

/// The guard that exists must not eat ordinary nesting: a quoted list
/// three deep is normal authoring, and every level still renders.
#[test]
fn ordinary_nesting_untouched() {
    let doc = silica_markdown::parse("> - one\n>   - two\n>     - three\n");
    let html = silica_markdown::html::render_html(&doc).to_string();
    assert!(html.contains("<blockquote>"), "{html}");
    assert!(html.contains("<li>one"), "{html}");
    assert!(html.contains("<li>three"), "{html}");
}

/// A wall of unmatched special bytes is one text node per byte, so joining
/// those runs has to stay linear: the editor reparses the note on every
/// keystroke. The bound is wide enough for a loaded CI box and far above the
/// linear cost, while the quadratic join it replaces needed tens of seconds.
#[test]
fn unmatched_special_bytes_parse_in_linear_time() {
    for src in [
        "&".repeat(80_000),
        "[[".repeat(40_000),
        "&<[#%^!".repeat(12_000),
    ] {
        let started = std::time::Instant::now();
        let doc = silica_markdown::parse(&src);
        let elapsed = started.elapsed();
        assert!(
            elapsed < std::time::Duration::from_secs(2),
            "{} bytes of unmatched specials parsed in {elapsed:?}",
            src.len()
        );
        assert_eq!(doc.blocks.len(), 1, "{} bytes", src.len());
    }
}

/// The join must still join: a run of unmatched specials renders as one text
/// run holding the source exactly as written.
#[test]
fn unmatched_special_bytes_render_as_one_text_run() {
    let src = "&".repeat(500);
    let html = silica_markdown::html::render_html(&silica_markdown::parse(&src));
    // * Every byte is entity-escaped on the way out, so the expected output
    // * is the source with each `&` turned into that escape.
    let escaped = src.replace('&', "\u{26}amp;");
    assert_eq!(html, format!("<p>{escaped}</p>\n"));
}
