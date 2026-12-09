//! Inverted term index for vault-wide search.
//!
//! `TermIndex` maps each term to the set of file paths that contain it.
//! `run_search` uses it to narrow the candidate set before running the
//! full `Search` matcher, so a query like `foo bar` only touches notes
//! that contain both terms instead of scanning every note in the vault.
//!
//! Keys live on the matcher's basis — `silica_search::terms`, accents
//! folded away and lowercased — so a note's `café` and a query's `cafe`
//! share one key. A key answers a query term when it *contains* it: the
//! matcher matches terms as substrings, so an exact-key lookup would
//! drop `silica` from a note whose only token is `silicate`.
//!
//! The index is maintained incrementally: `insert` adds a path's terms,
//! `insert_file` adds a note's terms and its file name, `remove` drops a
//! path entirely, and a rebuild reconstructs from scratch.

use std::collections::{HashMap, HashSet};

/// `term` → set of vault-relative paths containing it.
pub struct TermIndex {
    map: HashMap<String, HashSet<String>>,
}

impl Default for TermIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl TermIndex {
    pub fn new() -> Self {
        Self {
            map: HashMap::new(),
        }
    }

    /// Add `path`'s terms to the index. Replaces any previous entry for
    /// the same path (call `remove` first if you want to avoid a transient
    /// duplicate during a modify).
    pub fn insert(&mut self, path: &str, text: &str) {
        for term in silica_search::terms(text) {
            self.map.entry(term).or_default().insert(path.to_string());
        }
    }

    /// Index a note's content and its file name: a bare term matches both,
    /// so a note named `Quartz.md` is a candidate for `quartz` even when
    /// its text never says the word.
    pub fn insert_file(&mut self, path: &str, text: &str) {
        self.insert(path, text);
        let name = path.rsplit('/').next().unwrap_or(path);
        self.insert(path, name);
    }

    /// Remove `path` from every term's posting list.
    pub fn remove(&mut self, path: &str) {
        let to_drop: Vec<String> = self
            .map
            .iter_mut()
            .filter_map(|(term, paths)| {
                paths.remove(path);
                if paths.is_empty() {
                    Some(term.clone())
                } else {
                    None
                }
            })
            .collect();
        for term in to_drop {
            self.map.remove(&term);
        }
    }

    /// Paths that contain *every* term in `terms` (AND semantics). A key
    /// answers a term when the key contains it, so `silica` also answers
    /// the note whose only token is `silicate`. An empty term list
    /// matches nothing — a search with no terms should return no results,
    /// matching Obsidian's `startSearch` behavior.
    pub fn candidates(&self, terms: &[&str]) -> Vec<String> {
        if terms.is_empty() {
            return Vec::new();
        }
        let mut result: Option<HashSet<&str>> = None;
        for term in terms {
            let mut paths: HashSet<&str> = HashSet::new();
            for (key, posting) in &self.map {
                if key.contains(term) {
                    paths.extend(posting.iter().map(String::as_str));
                }
            }
            result = Some(match result {
                None => paths,
                Some(prev) => prev.intersection(&paths).copied().collect(),
            });
        }
        result
            .map(|s| {
                let mut v: Vec<String> = s.into_iter().map(String::from).collect();
                v.sort();
                v
            })
            .unwrap_or_default()
    }

    /// Number of distinct terms in the index.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_insert_and_candidates() {
        let mut idx = TermIndex::new();
        idx.insert("a.md", "alpha beta gamma");
        idx.insert("b.md", "beta delta");
        idx.insert("c.md", "alpha gamma");

        let found = idx.candidates(&["alpha", "gamma"]);
        assert_eq!(found, vec!["a.md", "c.md"]);

        let found = idx.candidates(&["delta"]);
        assert_eq!(found, vec!["b.md"]);

        let found = idx.candidates(&["zeta"]);
        assert!(found.is_empty());

        let found = idx.candidates(&[]);
        assert!(found.is_empty());
    }

    #[test]
    fn a_key_answers_a_term_it_contains() {
        // * The matcher matches terms as substrings, so the pre-filter
        //   must not require the key to equal the term: `silica` finds the
        //   note whose only token is `silicate`, and the matcher still
        //   decides which of the two really matches.
        let mut idx = TermIndex::new();
        idx.insert("exact.md", "silica plain");
        idx.insert("sub.md", "silicate only");

        assert_eq!(idx.candidates(&["silica"]), vec!["exact.md", "sub.md"]);
        // * The other direction is the same lookup: `silicat` is a
        //   substring of one key only.
        assert_eq!(idx.candidates(&["silicat"]), vec!["sub.md"]);
    }

    #[test]
    fn keys_share_the_matchers_folded_basis() {
        // * `café` and `cafe` are one key: the query side folds too, so
        //   both spellings find both notes.
        let mut idx = TermIndex::new();
        idx.insert("plain.md", "cafe spelled plain ascii here");
        idx.insert("accent.md", "a note about café only");

        assert_eq!(idx.candidates(&["cafe"]), vec!["accent.md", "plain.md"]);
    }

    #[test]
    fn insert_file_indexes_the_name_as_well() {
        // * A bare term matches the file name; without the name in the
        //   index, `quartz` would drop the only note that has it.
        let mut idx = TermIndex::new();
        idx.insert_file("folder/Quartz.md", "unrelated words here");

        assert!(idx
            .candidates(&["quartz"])
            .contains(&"folder/Quartz.md".into()));
        assert!(idx.candidates(&["md"]).contains(&"folder/Quartz.md".into()));
        assert!(idx
            .candidates(&["unrelated"])
            .contains(&"folder/Quartz.md".into()));
    }

    #[test]
    fn remove_drops_path() {
        let mut idx = TermIndex::new();
        idx.insert("a.md", "alpha beta");
        idx.insert("b.md", "beta gamma");
        idx.remove("a.md");

        let found = idx.candidates(&["alpha"]);
        assert!(found.is_empty());
        let found = idx.candidates(&["beta"]);
        assert_eq!(found, vec!["b.md"]);
    }
}
