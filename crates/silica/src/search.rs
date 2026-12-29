//! The Search view (Ctrl+Shift+F): Obsidian's `search-row` (the query
//! field with its Match case decorator and clear button, then the Search
//! settings button), the "Explain search terms" block, the three settings
//! toggles, the `search-results-info` bar (result count with its menu, the
//! sort order) and the result list — a title row per file over a card of
//! its matches, each match wrapping with the matched text highlighted.
//!
//! Each change to the query runs the compiled search over every indexed
//! note on the background executor; a generation counter drops results of
//! superseded runs. Changing the sort order re-sorts the list it has, the
//! way Obsidian's `setSortOrder` does, without running the query again.
//!
//! The six keys Obsidian serialises for the leaf (`query`, `matchingCase`,
//! `explainSearch`, `collapseAll`, `extraContext`, `sortOrder`) live here;
//! the workspace reads and writes them through [`SearchPane::restore`] and
//! [`SearchPane::leaf_state`].

use crate::a11y::Accessible;
use crate::assets::icon;
use crate::canvas::menu::tooltip;
use crate::explorer::SortOrder;
use crate::text_input::{InputEvent, TextInput};
use crate::theme::{Theme, FONT_UI_SMALL, FONT_UI_SMALLER, ICON_SIZE};
use crate::workspace::{Changes, VaultState};
use gpui::{
    anchored, deferred, div, list, prelude::*, px, relative, rgb, Anchor, App, ClickEvent, Context,
    Entity, EventEmitter, FocusHandle, Focusable, HighlightStyle, ListAlignment, ListState,
    MouseButton, Pixels, Point, SharedString, StyledText, Subscription, Window,
};
use rayon::prelude::*;
use serde_json::{json, Value};
use silica_cache::{all_tags, CachedMetadata};
use silica_formats::canvas::{Canvas, NodeType};
use silica_formats::FileKind;
use silica_markdown::html::render_html;
use silica_search::{
    context_window, index_terms, match_lines, natural_cmp, parse, MatchLine, Query, Search,
    SearchFile, TaskLine,
};
use silica_vault::FileChange;
use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Range;
use std::sync::Arc;

#[derive(Debug, Clone)]
pub struct FileResult {
    pub path: String,
    pub name: String,
    /// Hit ranges inside `name`, when the query matched the file name.
    pub name_ranges: Vec<Range<usize>>,
    /// Ranges of `path` a `path:` term matched.
    pub path_ranges: Vec<Range<usize>>,
    /// Rendered preview of the note's text: markdown → text, capped at
    /// `PREVIEW_MAX` chars with an ellipsis, shown under the file name.
    pub preview: String,
    pub matches: Vec<MatchLine>,
    /// Every hit range in the note's text, for the context a row grows
    /// into when it is asked for more.
    pub hits: Vec<Range<usize>>,
    /// The file's times, for the four time orders.
    pub mtime: u64,
    pub ctime: u64,
    /// For a canvas, the text its matches were found in: its text cards in
    /// file order, one after another with a line break between. `None` for a
    /// note, whose text is the vault's.
    pub text: Option<Arc<String>>,
}

impl FileResult {
    /// What this file contributes to the result count: one per occurrence in
    /// the text (`hits`), one per name hit, and what a `path:` match adds.
    /// Obsidian counts name hits in the total but leaves them out of the
    /// number beside the file name. A canvas's card matches count nothing,
    /// and its row has no number (a canvas of four matching lines and a note
    /// of one read "2 results", the second a canvas's name).
    fn results(&self) -> usize {
        let hits = if self.text.is_some() {
            0
        } else {
            self.hits.len()
        };
        hits + self.name_ranges.len() + self.path_hits()
    }

    /// What a `path:` match adds: its own hits and, once the title is the
    /// path, every name hit a second time (Obsidian copies the name's ranges
    /// into the path's without merging them).
    fn path_hits(&self) -> usize {
        if self.path_ranges.is_empty() {
            0
        } else {
            self.path_ranges.len() + self.name_ranges.len()
        }
    }

    /// The number beside the file name: its occurrences in the text plus the
    /// path hits, never a name hit's on its own; empty at zero (a name-only
    /// hit, a canvas, a `file:` match).
    fn flair(&self) -> SharedString {
        let hits = if self.text.is_some() {
            0
        } else {
            self.hits.len()
        };
        match hits + self.path_hits() {
            0 => SharedString::default(),
            n => n.to_string().into(),
        }
    }

    /// The text the match rows are lines of: the canvas's cards, or the
    /// note's text in `texts`.
    fn text(&self, texts: &HashMap<String, Arc<String>>) -> Option<Arc<String>> {
        self.text.clone().or_else(|| texts.get(&self.path).cloned())
    }

    /// Where a click on a match row goes. A canvas opens as it is, since
    /// its offsets are into the cards, not the file.
    fn open_offset(&self, offset: usize) -> Option<usize> {
        self.text.is_none().then_some(offset)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Row {
    File { ix: usize },
    Match { ix: usize, m: usize },
}

impl Row {
    fn file(self) -> usize {
        match self {
            Row::File { ix } | Row::Match { ix, .. } => ix,
        }
    }
}

/// How a row's text is highlighted. `Name` is a file title's (13 px text
/// colour kept), `Match` a context line's; both carry only the background,
/// as Obsidian's `search-result-file-matched-text` does.
#[derive(Clone, Copy)]
enum Highlight {
    Name,
    Match,
}

#[derive(Debug, Clone)]
pub enum SearchEvent {
    /// Open a file at a byte offset.
    Open(String, Option<usize>),
    /// Open a file in a new tab.
    OpenInNewTab(String),
    /// Open a file to the right of the current tab.
    OpenToRight(String),
    /// Rename a file.
    Rename(String),
    /// Delete a file.
    Delete(String),
    /// Copy a file path to the clipboard.
    CopyPath(String),
    /// Open a file in the default app.
    OpenInDefaultApp(String),
    /// Open a file in a popout window.
    OpenInPopout(String),
    /// "Bookmark..." from the count's menu: bookmark this query.
    Bookmark(String),
    /// "Copy search results" from the count's menu: open the copy modal
    /// over the listed files, in list order.
    CopyResults(Vec<CopyEntry>),
    /// Escape with nothing left to clear: the keyboard goes back to the
    /// main view.
    Dismiss,
    /// One of the six serialised keys changed; the layout wants saving.
    StateChanged,
    /// Vault files were modified by a replace operation.
    FilesChanged(Changes),
}

/// What was right-clicked in the search results.
#[derive(Debug, Clone, PartialEq, Eq)]
enum SearchTarget {
    /// A file row, by vault-relative path.
    File(String),
}

/// One line of the "Copy search results" modal: a file in the result list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyEntry {
    pub path: String,
    pub name: String,
}

/// `.search-result-container` padding, and the row metrics inside it.
const CONTAINER_PAD: f32 = 12.;
const FILE_ROW_HEIGHT: f32 = 25.;
/// The accent at a third: Obsidian's match-row hover wash.
const HOVER_ALPHA: f32 = 0.33;
/// The accent at a tenth: the wash behind an active header button.
const ACTIVE_ALPHA: f32 = 0.1;
/// The most rendered characters a result row's preview line may show; a
/// longer preview is cut with a trailing ellipsis.
const PREVIEW_MAX: usize = 200;
/// How many results, after the sort, get a rendered preview. A broad query
/// over a large vault matches thousands of notes; rendering each one's
/// preview turns a 200 ms search into seconds of markdown work for rows
/// nobody scrolled to.
const PREVIEW_LIMIT: usize = 200;

/// Results of one query, keyed by its text and `matchingCase`. A repeated
/// identical query — a reader clearing the field and retyping it, or
/// re-submitting after a settings toggle — answers instantly instead of
/// scanning the whole vault again. The sort order is applied on read, so it
/// is not part of the key. The cache is dropped when the vault changes
/// (`rerun`) or a new state arrives (`set_state`), because a memoized list
/// is only valid for the vault it was computed over.
#[derive(Default)]
pub struct SearchCache {
    entries: HashMap<(String, bool), Vec<FileResult>>,
    /// Insertion order, oldest first: what to drop when the cache is full.
    order: VecDeque<(String, bool)>,
}

/// How many queries a search pane remembers. A session replays the same
/// handful; past that the match is rescanning the vault anyway.
const SEARCH_CACHE_KEEP: usize = 16;

impl SearchCache {
    fn get(&mut self, query: &str, matching_case: bool) -> Option<Vec<FileResult>> {
        self.entries
            .get(&(query.to_string(), matching_case))
            .cloned()
    }

    fn insert(&mut self, query: &str, matching_case: bool, results: Vec<FileResult>) {
        let key = (query.to_string(), matching_case);
        if self.entries.insert(key.clone(), results).is_none() {
            self.order.push_back(key);
            while self.order.len() > SEARCH_CACHE_KEEP {
                if let Some(old) = self.order.pop_front() {
                    self.entries.remove(&old);
                }
            }
        }
    }

    fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
    }
}

pub struct SearchPane {
    input: Entity<TextInput>,
    replace_input: Entity<TextInput>,
    replace_open: bool,
    state: Option<Arc<VaultState>>,
    results: Vec<FileResult>,
    /// `matchingCase`: the Match case decorator in the field.
    matching_case: bool,
    /// `explainSearch`: the block above the settings describing the query.
    explain: bool,
    /// `collapseAll`: every file row starts folded.
    collapse_all: bool,
    /// `extraContext`: a match shows the lines either side of its own.
    extra_context: bool,
    /// `sortOrder`.
    sort: SortOrder,
    /// Whether the settings section is shown (not serialised).
    settings_open: bool,
    /// A non-empty query has run this session: an emptied one then reads
    /// "0 results" rather than nothing, as Obsidian's count does.
    has_run: bool,
    /// Results of one query, keyed by its text and `matchingCase`.
    cache: SearchCache,
    /// Files whose fold differs from `collapse_all`. Keyed by path so a
    /// re-run over a changed vault leaves the user's folds alone.
    toggled: HashSet<String>,
    /// Lines of context a match grew by its chevrons: (before, after),
    /// keyed by file and line offset.
    expanded: HashMap<(String, usize), (usize, usize)>,
    rows: Vec<Row>,
    /// The row the keyboard is on (Obsidian's `has-focus`).
    focused: Option<usize>,
    list: ListState,
    error: Option<SharedString>,
    generation: u64,
    count_menu_open: bool,
    sort_menu_open: bool,
    menu_at: Point<Pixels>,
    /// A right-click context menu over a search result, if one is open.
    context_menu: Option<SearchMenu>,
    _subscriptions: Vec<Subscription>,
}

/// A right-click context menu over a search result.
struct SearchMenu {
    /// Where the menu should appear, in viewport pixels.
    position: Point<Pixels>,
    /// What was right-clicked.
    target: SearchTarget,
}

/// A context menu row: what Obsidian draws, and what Silica emits when it
/// is clicked.
struct SearchMenuItem {
    label: &'static str,
    icon: &'static str,
    event: SearchEvent,
}

/// The menu for a search target.
fn search_menu_items(target: &SearchTarget) -> Vec<SearchMenuItem> {
    use SearchEvent as E;
    let item = |label, icon, event| SearchMenuItem { label, icon, event };
    match target {
        SearchTarget::File(path) => vec![
            item(
                "Open in new tab",
                "file-plus",
                E::OpenInNewTab(path.clone()),
            ),
            item(
                "Open to the right",
                "separator-vertical",
                E::OpenToRight(path.clone()),
            ),
            item("Rename...", "pen-line", E::Rename(path.clone())),
            item("Delete", "trash-2", E::Delete(path.clone())),
            item("Copy path", "clipboard", E::CopyPath(path.clone())),
            item(
                "Open in default app",
                "arrow-up-right",
                E::OpenInDefaultApp(path.clone()),
            ),
            item(
                "Open in popout window",
                "external-link",
                E::OpenInPopout(path.clone()),
            ),
        ],
    }
}

impl EventEmitter<SearchEvent> for SearchPane {}

impl Focusable for SearchPane {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.focus_handle(cx)
    }
}

impl SearchPane {
    pub fn new(cx: &mut Context<Self>) -> SearchPane {
        let input = cx.new(|cx| {
            let mut input = TextInput::new("Search...", cx);
            // * Obsidian's `search-input-container`: the text starts 30 px
            //   in, behind the magnifier.
            input.set_pad_left(px(30.));
            input
        });
        let replace_input = cx.new(|cx| {
            let mut input = TextInput::new("Replace...", cx);
            input.set_pad_left(px(30.));
            input
        });
        let mut subscriptions = vec![cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            match event {
                InputEvent::Changed => {
                    // * A new query builds a new result list, the way
                    //   Obsidian's startSearch empties its own; only a re-run
                    //   over the same query keeps the folds.
                    this.toggled.clear();
                    this.expanded.clear();
                    this.focused = None;
                    this.run(cx);
                    cx.emit(SearchEvent::StateChanged);
                }
                InputEvent::Down => this.focus_step(1, cx),
                InputEvent::Up => this.focus_step(-1, cx),
                InputEvent::Submit => this.activate_focused(cx),
                InputEvent::Cancel => {
                    if this.focused.is_some() {
                        this.focused = None;
                        cx.notify();
                    } else {
                        cx.emit(SearchEvent::Dismiss);
                    }
                }
            }
        })];
        subscriptions.push(
            cx.subscribe(
                &replace_input,
                |this, _, event: &InputEvent, cx| match event {
                    InputEvent::Submit => this.replace_all(cx),
                    InputEvent::Cancel => {
                        this.replace_open = false;
                        cx.notify();
                    }
                    _ => {}
                },
            ),
        );
        SearchPane {
            input,
            replace_input,
            replace_open: false,
            state: None,
            results: Vec::new(),
            matching_case: false,
            explain: false,
            collapse_all: false,
            extra_context: false,
            sort: SortOrder::default(),
            settings_open: false,
            has_run: false,
            cache: SearchCache::default(),
            toggled: HashSet::new(),
            expanded: HashMap::new(),
            rows: Vec::new(),
            focused: None,
            list: ListState::new(0, ListAlignment::Top, px(400.)),
            error: None,
            generation: 0,
            count_menu_open: false,
            sort_menu_open: false,
            menu_at: Point::default(),
            context_menu: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn set_state(&mut self, state: Arc<VaultState>, cx: &mut Context<Self>) {
        self.state = Some(state);
        // * A new vault invalidates every memoized list: the same query is
        //   a different search over different files.
        self.cache.clear();
        self.run(cx);
    }

    /// Sets the field's text. The same text again is left alone: the field
    /// would report a change, and a change empties the folds and the focus
    /// and runs the query afresh, which a second Ctrl+Shift+F must not do.
    pub fn set_query(&mut self, query: &str, cx: &mut Context<Self>) {
        if self.input.read(cx).text() == query {
            return;
        }
        self.input.update(cx, |i, cx| i.set_text(query, cx));
    }

    pub fn query(&self, cx: &App) -> String {
        self.input.read(cx).text().to_string()
    }

    /// Runs the current query again, after the vault changed.
    pub fn rerun(&mut self, cx: &mut Context<Self>) {
        // * The vault changed, so every memoized list describes a vault that
        //   no longer exists: run fresh rather than serve a stale hit.
        self.cache.clear();
        self.run(cx);
    }

    #[allow(dead_code)]
    pub fn replace_focus_handle(&self, cx: &App) -> FocusHandle {
        self.replace_input.focus_handle(cx)
    }

    #[allow(dead_code)]
    pub fn set_replace_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.replace_open != open {
            self.replace_open = open;
            cx.notify();
        }
    }

    #[allow(dead_code)]
    pub fn replace_open(&self) -> bool {
        self.replace_open
    }

    #[allow(dead_code)]
    pub fn set_replace_text(&mut self, text: &str, cx: &mut Context<Self>) {
        self.replace_input.update(cx, |i, cx| i.set_text(text, cx));
    }

    #[allow(dead_code)]
    pub fn open_replace(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.replace_open = true;
        window.focus(&self.replace_input.focus_handle(cx), cx);
        cx.notify();
    }

    pub fn replace_all(&mut self, cx: &mut Context<Self>) {
        self.replace_paths(None, cx);
    }

    pub fn replace_file(&mut self, path: &str, cx: &mut Context<Self>) {
        self.replace_paths(Some(path), cx);
    }

    fn replace_paths(&mut self, target_path: Option<&str>, cx: &mut Context<Self>) {
        let Some(state) = self.state.clone() else {
            return;
        };
        let query = self.input.read(cx).text().trim().to_string();
        if query.is_empty() {
            return;
        }
        let replacement = self.replace_input.read(cx).text().to_string();
        let re = regex_for_query(&query, self.matching_case);

        let mut modified = Vec::new();
        let mut failed: Vec<String> = Vec::new();
        for file in &self.results {
            if let Some(target) = target_path {
                if file.path != target {
                    continue;
                }
            }
            if file.hits.is_empty() {
                continue;
            }
            // Always read fresh from disk: the index text may be stale (up to
            // a watcher tick behind an external edit), and applying stale byte
            // offsets to a changed file would corrupt it.
            let disk_path = state.vault().absolute(&file.path);
            let Ok(disk_text) = std::fs::read_to_string(&disk_path) else {
                failed.push(format!("{}: cannot read from disk", file.path));
                continue;
            };
            // The hit offsets were computed against the indexed text. If the
            // file changed on disk since the last absorb, refuse to clobber it.
            if let Some(indexed_text) = state.texts().get(&file.path) {
                if indexed_text.as_str() != disk_text.as_str() {
                    failed.push(format!(
                        "{}: changed on disk since indexing; re-run search",
                        file.path
                    ));
                    continue;
                }
            }
            let new_text = apply_replacements(&disk_text, &file.hits, re.as_ref(), &replacement);
            if new_text == disk_text {
                continue;
            }
            match state.vault().write_bytes(&file.path, new_text.as_bytes()) {
                Ok(()) => modified.push(FileChange::Modified(file.path.clone())),
                Err(err) => failed.push(format!("{0}: {err}", file.path)),
            }
        }

        if !failed.is_empty() {
            self.error = Some(failed.join("\n").into());
        } else {
            self.error = None;
        }
        if !modified.is_empty() {
            let changes = state.absorb(modified);
            cx.emit(SearchEvent::FilesChanged(changes));
        }
    }

    // ----- leaf state ---------------------------------------------------------

    /// The leaf's `state` from `workspace.json`: the six keys Obsidian
    /// writes, each at its default when missing or unreadable. The query
    /// is set last so the search it starts sees the other five.
    pub fn restore(&mut self, state: &Value, cx: &mut Context<Self>) {
        let flag = |key: &str| state.get(key).and_then(Value::as_bool).unwrap_or(false);
        self.matching_case = flag("matchingCase");
        self.explain = flag("explainSearch");
        self.collapse_all = flag("collapseAll");
        self.extra_context = flag("extraContext");
        self.sort = state
            .get("sortOrder")
            .and_then(Value::as_str)
            .and_then(SortOrder::parse)
            .unwrap_or_default();
        let query = state
            .get("query")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        self.set_query(&query, cx);
        cx.notify();
    }

    /// The six keys, in the order Obsidian emits them.
    pub fn leaf_state(&self, cx: &App) -> Vec<(&'static str, Value)> {
        vec![
            ("query", json!(self.input.read(cx).text())),
            ("matchingCase", json!(self.matching_case)),
            ("explainSearch", json!(self.explain)),
            ("collapseAll", json!(self.collapse_all)),
            ("extraContext", json!(self.extra_context)),
            ("sortOrder", json!(self.sort.as_str())),
        ]
    }

    /// What the pane is showing, for the control socket's state dump: the
    /// count of the summary line and the files behind it, the message a bad
    /// query produced, the settings, the focused row and the result rows
    /// themselves. A collapsed file still reports its matches, since the
    /// count beside its name does too.
    pub fn describe(&self, rows: usize, cx: &App) -> Value {
        let total: usize = self.results.iter().map(FileResult::results).sum();
        // * The note text turns a match's byte offset into a line number; it is
        //   absent for a file the vault dropped since the search ran.
        let texts = self.state.as_ref().map(|state| state.texts());
        let results: Vec<Value> = self
            .results
            .iter()
            .take(rows)
            .map(|file| {
                let text = texts.as_ref().and_then(|t| file.text(t));
                let hits = file.matches.len();
                let matches: Vec<Value> = file
                    .matches
                    .iter()
                    .take(rows)
                    .map(|m| {
                        json!({
                            "line": text.as_ref().and_then(|t| line_number(t.as_str(), m.offset)),
                            "text": m.snippet,
                        })
                    })
                    .collect();
                // * One note can hold more hits than the dump carries, so it
                //   says how many it has, the same way every other capped list
                //   in the dump does: `null` when nothing was dropped.
                let shown = matches.len();
                json!({
                    "path": file.path,
                    "name": file.name,
                    "name_match": !file.name_ranges.is_empty(),
                    "collapsed": self.is_collapsed(&file.path),
                    "matches": matches,
                    "matches_total": if hits > shown { Some(hits) } else { None },
                })
            })
            .collect();
        let focused = self
            .focused
            .and_then(|ix| self.rows.get(ix))
            .map(|row| match row {
                Row::File { ix } => json!({"path": self.results[*ix].path, "match": Value::Null}),
                Row::Match { ix, m } => json!({"path": self.results[*ix].path, "match": m}),
            });
        json!({
            "query": self.input.read(cx).text(),
            "error": self.error,
            "files": self.results.len(),
            "matches": total,
            "count": self.count_text(cx),
            "matching_case": self.matching_case,
            "explain": self.explain,
            "collapse_all": self.collapse_all,
            "extra_context": self.extra_context,
            "sort_order": self.sort.as_str(),
            "settings_open": self.settings_open,
            "focused": focused,
            "scroll_top": self.list.logical_scroll_top().item_ix,
            "results": results,
        })
    }

    // ----- running ------------------------------------------------------------

    fn run(&mut self, cx: &mut Context<Self>) {
        let query = self.input.read(cx).text().trim().to_string();
        self.generation += 1;
        let generation = self.generation;
        let Some(state) = self.state.clone() else {
            return;
        };
        if query.is_empty() {
            self.results.clear();
            self.error = None;
            self.replace_rows();
            cx.notify();
            return;
        }
        self.has_run = true;
        // * The same query again answers from the cache: a reader retyping
        //   what they just cleared, or toggling a setting off and on, is
        //   the repeat, and re-scanning the vault for it is seconds on a
        //   large vault. The vault changed -> `rerun` emptied the cache.
        if let Some(hits) = self.cache.get(&query, self.matching_case) {
            let mut results = hits;
            sort_results(&mut results, self.sort);
            self.results = results;
            self.replace_rows();
            cx.notify();
            return;
        }
        let tree = match parse(&query) {
            Ok(t) => t,
            Err(e) => {
                self.error = Some(e.to_string().into());
                self.results.clear();
                self.replace_rows();
                cx.notify();
                return;
            }
        };
        let tree = if self.matching_case {
            Query::CaseSensitive(Box::new(tree))
        } else {
            tree
        };
        let search = match Search::from_query(tree) {
            Ok(s) => s,
            Err(e) => {
                self.error = Some(e.to_string().into());
                self.results.clear();
                self.replace_rows();
                cx.notify();
                return;
            }
        };
        if search.is_empty() {
            // * `(`, `"`, a bare `OR`: the parser read what it could and found
            //   no term. Obsidian's startSearch returns before adding a result
            //   rather than listing the vault.
            self.results.clear();
            self.error = None;
            self.replace_rows();
            cx.notify();
            return;
        }
        self.error = None;
        let order = self.sort;
        let cache_key = (query, self.matching_case);
        cx.spawn(async move |this, cx| {
            let results = cx
                .background_executor()
                .spawn(async move {
                    let mut results = run_search(&search, &state);
                    sort_results(&mut results, order);
                    results
                })
                .await;
            this.update(cx, |pane, cx| {
                if pane.generation != generation {
                    return;
                }
                pane.cache
                    .insert(&cache_key.0, cache_key.1, results.clone());
                pane.results = results;
                pane.replace_rows();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn is_collapsed(&self, path: &str) -> bool {
        self.collapse_all ^ self.toggled.contains(path)
    }

    fn rebuild_rows(&mut self) {
        // * A file the new results dropped forgets its fold and its context.
        let live: HashSet<&str> = self.results.iter().map(|f| f.path.as_str()).collect();
        self.toggled.retain(|p| live.contains(p.as_str()));
        self.expanded.retain(|(p, _), _| live.contains(p.as_str()));
        let old = self.rows.len();
        self.rows.clear();
        for (ix, file) in self.results.iter().enumerate() {
            self.rows.push(Row::File { ix });
            if !self.is_collapsed(&file.path) {
                for m in 0..file.matches.len() {
                    self.rows.push(Row::Match { ix, m });
                }
            }
        }
        if self.rows.is_empty() {
            self.focused = None;
        } else if let Some(f) = self.focused.as_mut() {
            *f = (*f).min(self.rows.len() - 1);
        }
        // * Replacing the items keeps the scroll position where a reset would
        //   not; every row is measured again at the next paint.
        self.list.splice(0..old, self.rows.len());
    }

    /// A new result list: rows rebuilt and the list back at its top.
    fn replace_rows(&mut self) {
        self.rebuild_rows();
        self.list.reset(self.rows.len());
    }

    // ----- folds, focus, settings ---------------------------------------------

    fn toggle(&mut self, path: String, cx: &mut Context<Self>) {
        if !self.toggled.remove(&path) {
            self.toggled.insert(path);
        }
        self.rebuild_rows();
        cx.notify();
    }

    /// Opens the context menu over a search result at the pointer's
    /// position, as Obsidian's right-click on a result row does.
    fn open_menu(&mut self, ix: usize, position: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get(ix).copied() else {
            return;
        };
        match row {
            Row::File { ix } => {
                let path = self.results[ix].path.clone();
                self.context_menu = Some(SearchMenu {
                    position,
                    target: SearchTarget::File(path),
                });
                cx.notify();
            }
            Row::Match { ix, .. } => {
                let path = self.results[ix].path.clone();
                self.context_menu = Some(SearchMenu {
                    position,
                    target: SearchTarget::File(path),
                });
                cx.notify();
            }
        }
    }

    /// Closes the open context menu, as clicking outside one does.
    fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.context_menu.take().is_some() {
            cx.notify();
        }
    }

    /// Folds or unfolds the focused row's file: Left folds, Right unfolds,
    /// as Obsidian's `onKeyArrowLeftInFocus` and `Right` do. True when the
    /// key did something.
    fn fold_focused(&mut self, collapse: bool, cx: &mut Context<Self>) -> bool {
        let Some(row) = self.focused.and_then(|ix| self.rows.get(ix).copied()) else {
            return false;
        };
        let path = self.results[row.file()].path.clone();
        if self.is_collapsed(&path) == collapse {
            return true;
        }
        // * Focus follows the file row, which is the one left on screen.
        if collapse {
            self.focused = self
                .rows
                .iter()
                .position(|r| *r == Row::File { ix: row.file() });
        }
        self.toggle(path, cx);
        true
    }

    fn focus_step(&mut self, delta: isize, cx: &mut Context<Self>) {
        if self.rows.is_empty() {
            return;
        }
        let next = match self.focused {
            None if delta > 0 => Some(0),
            None => None,
            Some(ix) => {
                let n = ix as isize + delta;
                if n < 0 {
                    None
                } else {
                    Some((n as usize).min(self.rows.len() - 1))
                }
            }
        };
        self.focused = next;
        if let Some(ix) = next {
            self.list.scroll_to_reveal_item(ix);
        }
        cx.notify();
    }

    /// Enter on a focused row: the file, at the match when it is one, as
    /// `onKeyEnterInFocus` calls `onResultClick`.
    fn activate_focused(&mut self, cx: &mut Context<Self>) {
        let Some(row) = self.focused.and_then(|ix| self.rows.get(ix).copied()) else {
            return;
        };
        let file = &self.results[row.file()];
        let offset = match row {
            Row::File { .. } => None,
            Row::Match { m, .. } => file.open_offset(file.matches[m].offset),
        };
        cx.emit(SearchEvent::Open(file.path.clone(), offset));
    }

    fn set_matching_case(&mut self, on: bool, cx: &mut Context<Self>) {
        self.matching_case = on;
        self.run(cx);
        cx.emit(SearchEvent::StateChanged);
        cx.notify();
    }

    fn set_collapse_all(&mut self, on: bool, cx: &mut Context<Self>) {
        self.collapse_all = on;
        self.toggled.clear();
        self.rebuild_rows();
        cx.emit(SearchEvent::StateChanged);
        cx.notify();
    }

    fn set_extra_context(&mut self, on: bool, cx: &mut Context<Self>) {
        self.extra_context = on;
        // * Every match's height changes: measure them again.
        self.list.splice(0..self.rows.len(), self.rows.len());
        cx.emit(SearchEvent::StateChanged);
        cx.notify();
    }

    fn set_explain(&mut self, on: bool, cx: &mut Context<Self>) {
        self.explain = on;
        cx.emit(SearchEvent::StateChanged);
        cx.notify();
    }

    /// `setSortOrder`: the list it has, in the new order; the query does
    /// not run again, and the folds and the focused file stay.
    fn set_sort(&mut self, order: SortOrder, cx: &mut Context<Self>) {
        self.sort_menu_open = false;
        if order == self.sort {
            cx.notify();
            return;
        }
        self.sort = order;
        let focused_path = self
            .focused
            .and_then(|ix| self.rows.get(ix))
            .map(|r| self.results[r.file()].path.clone());
        sort_results(&mut self.results, order);
        self.rebuild_rows();
        if let Some(path) = focused_path {
            self.focused = self
                .rows
                .iter()
                .position(|r| matches!(r, Row::File { ix } if self.results[*ix].path == path));
        }
        cx.emit(SearchEvent::StateChanged);
        cx.notify();
    }

    /// One more line of context above or below a match (its chevrons).
    fn grow_context(&mut self, path: String, offset: usize, above: bool, cx: &mut Context<Self>) {
        let entry = self.expanded.entry((path, offset)).or_insert((0, 0));
        if above {
            entry.0 += 1;
        } else {
            entry.1 += 1;
        }
        self.list.splice(0..self.rows.len(), self.rows.len());
        cx.notify();
    }

    /// Left and Right fold and unfold the focused file before the field
    /// moves its caret; with no row focused they stay the field's. gpui
    /// dispatches a key's action before any key listener sees the key, so
    /// this takes the field's own actions in the capture phase.
    fn capture_left(
        &mut self,
        _: &crate::text_input::Left,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.fold_focused(true, cx) {
            cx.stop_propagation();
        }
    }

    fn capture_right(
        &mut self,
        _: &crate::text_input::Right,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.fold_focused(false, cx) {
            cx.stop_propagation();
        }
    }

    // ----- text ---------------------------------------------------------------

    /// The text of the count control: Obsidian's `labelResultCount`, "0
    /// results" once a query has run this session, nothing before.
    fn count_text(&self, cx: &App) -> SharedString {
        if let Some(err) = &self.error {
            return err.clone();
        }
        let total: usize = self.results.iter().map(FileResult::results).sum();
        if self.input.read(cx).text().trim().is_empty() && !self.has_run {
            return SharedString::default();
        }
        // * The count names no file count; a file name hit counts as one.
        format!("{total} results").into()
    }

    /// The files in list order, for "Copy search results".
    fn copy_entries(&self) -> Vec<CopyEntry> {
        self.results
            .iter()
            .map(|f| CopyEntry {
                path: f.path.clone(),
                name: f.name.clone(),
            })
            .collect()
    }

    /// What a match row shows: the windowed line, or whole lines with
    /// context once "Show more context" is on or its chevrons were pressed.
    fn match_text(&self, file: &FileResult, m: &MatchLine) -> MatchLine {
        let grown = self
            .expanded
            .get(&(file.path.clone(), m.offset))
            .copied()
            .unwrap_or((0, 0));
        let extra = usize::from(self.extra_context);
        let (before, after) = (extra + grown.0, extra + grown.1);
        if before == 0 && after == 0 {
            return m.clone();
        }
        let Some(texts) = self.state.as_ref().map(|s| s.texts()) else {
            return m.clone();
        };
        let Some(text) = file.text(&texts) else {
            return m.clone();
        };
        context_window(&text, m.offset, before, after, &file.hits)
    }

    // ----- rendering ----------------------------------------------------------

    fn render_row(
        &mut self,
        row_ix: usize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let theme = cx.global::<Theme>().clone();
        let Some(row) = self.rows.get(row_ix).copied() else {
            return div().into_any_element();
        };
        let focused = self.focused == Some(row_ix);
        match row {
            Row::File { ix } => self.render_file_row(ix, row_ix, focused, &theme, cx),
            Row::Match { ix, m } => self.render_match_row(ix, m, row_ix, focused, &theme, cx),
        }
    }

    /// Obsidian's `tree-item-self search-result-file-title`: 13 px text in
    /// a 25 px row with an 8 px radius, padded 24 px at the left where the
    /// collapse chevron sits, the match count as a faint flair at the right.
    fn render_file_row(
        &self,
        ix: usize,
        row_ix: usize,
        focused: bool,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let file = &self.results[ix];
        let preview = file.preview.clone();
        let collapsed = self.is_collapsed(&file.path);
        let path = file.path.clone();
        let name = StyledText::new(SharedString::from(file.name.clone()))
            .with_highlights(highlights(&file.name_ranges, Highlight::Name, theme));
        let count: SharedString = file.flair();
        let replace_btn = (self.replace_open && !file.hits.is_empty()).then(|| {
            let file_path = file.path.clone();
            div()
                .id(("search-file-replace", row_ix))
                .w(px(20.))
                .h(px(20.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(4.))
                .cursor_pointer()
                .hover(|s| s.bg(theme.bg_alt))
                .tooltip(tooltip("Replace in this file"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.replace_file(&file_path, cx);
                }))
                .child(icon("arrow-left-right", 12., theme.text_muted))
        });
        div()
            .id(("search-file", row_ix))
            .a11y_button(path.clone())
            .relative()
            .w_full()
            .min_h(px(FILE_ROW_HEIGHT))
            .mb(px(2.))
            .pl(px(24.))
            .pr(px(8.))
            .flex()
            .flex_row()
            .items_center()
            .rounded(px(8.))
            .cursor_pointer()
            .hover(|s| s.bg(theme.bg_alt))
            .a11y_on_click(cx.listener(move |this, _, _, cx| {
                this.focused = Some(row_ix);
                this.toggle(path.clone(), cx)
            }))
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    this.open_menu(ix, event.position, cx)
                }),
            )
            .child(
                // * `tree-item-icon collapse-icon`: 16 px wide in the row's
                //   left gutter, the 10 px chevron faint at 85 %.
                div()
                    .absolute()
                    .left(px(4.))
                    .top(px(0.))
                    .w(px(16.))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .opacity(0.85)
                    .child(icon(
                        if collapsed {
                            "chevron-right"
                        } else {
                            "chevron-down"
                        },
                        10.,
                        theme.text_faint,
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(1.))
                    .child(
                        div()
                            .text_size(px(FONT_UI_SMALL))
                            .text_color(theme.text)
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(name),
                    )
                    .when(!preview.is_empty(), |col| {
                        col.child(
                            div()
                                .text_size(px(FONT_UI_SMALLER))
                                .text_color(theme.text_faint)
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(SharedString::from(preview)),
                        )
                    }),
            )
            .children(replace_btn)
            .child(
                div()
                    .flex_shrink_0()
                    .pl(px(8.))
                    .text_size(px(FONT_UI_SMALLER))
                    .text_color(theme.text_faint)
                    .child(count),
            )
            .children(focused.then(|| focus_ring(8., theme)))
            .into_any_element()
    }

    /// One `search-result-file-match` in its file's card
    /// (`search-result-file-matches`: the note's background, a 4 px radius,
    /// 4 px above and 8 px below). The rows are separate list items, so
    /// each paints its share of the card: the first its top corners, the
    /// last its bottom ones and the margin under it, and every row after
    /// the first the hairline above it. Under the pointer the row takes
    /// the accent wash and shows its "Show more context" chevrons.
    fn render_match_row(
        &self,
        ix: usize,
        m: usize,
        row_ix: usize,
        focused: bool,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let file = &self.results[ix];
        let line = &file.matches[m];
        let shown = self.match_text(file, line);
        let path = file.path.clone();
        let offset = line.offset;
        let open_at = file.open_offset(offset);
        let first = m == 0;
        let last = m + 1 == file.matches.len();
        let text = StyledText::new(SharedString::from(shown.snippet.clone()))
            .with_highlights(highlights(&shown.ranges, Highlight::Match, theme));
        // * Whether the note goes on above and below this line, which is
        //   when a chevron has something to show.
        let (has_above, has_below) = {
            let texts = self.state.as_ref().map(|s| s.texts());
            let text = texts.as_ref().and_then(|t| file.text(t));
            match text {
                Some(t) => {
                    let end = t[offset.min(t.len())..]
                        .find('\n')
                        .map_or(t.len(), |i| offset + i);
                    (offset > 0, end + 1 < t.len())
                }
                None => (false, false),
            }
        };
        let mut wash = theme.accent;
        wash.a = HOVER_ALPHA;
        let chevron_path = path.clone();
        let chevron = move |up: bool, cx: &mut Context<Self>| {
            let path = chevron_path.clone();
            div()
                .id((
                    if up {
                        "search-more-above"
                    } else {
                        "search-more-below"
                    },
                    row_ix,
                ))
                .a11y_button("Show more context")
                .absolute()
                .right(px(2.))
                .when(up, |d| d.top(px(2.)))
                .when(!up, |d| d.bottom(px(2.)))
                .px(px(3.))
                .py(px(1.))
                .rounded(px(4.))
                .cursor_pointer()
                .invisible()
                .group_hover("search-match", |s| s.visible())
                .hover(|s| s.bg(theme.bg_alt))
                .tooltip(tooltip("Show more context"))
                .a11y_on_click(cx.listener(move |this, _, _, cx| {
                    this.grow_context(path.clone(), offset, up, cx);
                    cx.stop_propagation();
                }))
                .child(icon(
                    if up { "chevron-up" } else { "chevron-down" },
                    ICON_SIZE,
                    theme.text_faint,
                ))
        };
        let light = !theme.dark;
        div()
            .id(("search-match", row_ix))
            .a11y_button(format!("{}: {}", path, shown.snippet.trim()))
            .group("search-match")
            .relative()
            .w_full()
            .bg(theme.bg)
            .when(first, |d| d.mt(px(4.)).rounded_t(px(4.)))
            .when(last, |d| d.mb(px(8.)).rounded_b(px(4.)))
            // * The light theme rings the card with a hairline; the dark one
            //   has only the hairlines between rows.
            .when(light, |d| {
                d.border_l_1().border_r_1().border_color(theme.border)
            })
            .when(light && first, |d| d.border_t_1())
            .when(light && last, |d| d.border_b_1())
            .when(!first, |d| d.border_t_1().border_color(theme.border))
            .pl(px(12.))
            .pr(px(20.))
            .py(px(8.))
            .cursor_pointer()
            .hover(move |s| s.bg(wash))
            .a11y_on_click(cx.listener(move |this, _, _, cx| {
                this.focused = Some(row_ix);
                cx.emit(SearchEvent::Open(path.clone(), open_at));
            }))
            .child(
                div()
                    .text_size(px(FONT_UI_SMALLER))
                    .line_height(relative(1.3))
                    .text_color(theme.text_muted)
                    .group_hover("search-match", |s| s.text_color(theme.text))
                    .child(text),
            )
            .children(has_above.then(|| chevron(true, cx)))
            .children(has_below.then(|| chevron(false, cx)))
            .children(focused.then(|| focus_ring(4., theme)))
            .into_any_element()
    }

    /// `search-row`: the field with its magnifier, Match case decorator and
    /// clear button, then the Search settings button, 4 px apart.
    fn render_search_row(&mut self, theme: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let has_text = !self.input.read(cx).text().is_empty();
        // ! Room for the decorators the field's text must not run under:
        //   the clear button only shows with text.
        let pad = if has_text { 60. } else { 32. };
        self.input
            .update(cx, |input, _| input.set_pad_right(px(pad)));
        let matching = self.matching_case;
        let mut active_wash = theme.accent;
        active_wash.a = ACTIVE_ALPHA;
        let match_case = div()
            .id("search-match-case")
            .a11y_toggle_button("Match case", matching)
            .w(px(24.))
            .h(px(20.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .cursor_pointer()
            .when(matching, |d| d.bg(active_wash))
            .hover(|s| s.bg(theme.bg_alt))
            .tooltip(tooltip("Match case"))
            .a11y_on_click(cx.listener(move |this, _, _, cx| this.set_matching_case(!matching, cx)))
            .child(icon(
                "case-sensitive",
                ICON_SIZE,
                if matching {
                    theme.accent
                } else {
                    theme.text_muted
                },
            ));
        let clear = has_text.then(|| {
            div()
                .id("search-clear")
                .a11y_button("Clear search")
                .w(px(28.))
                .h(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .tooltip(tooltip("Clear search"))
                .a11y_on_click(cx.listener(|this, _, window, cx| {
                    this.set_query("", cx);
                    window.focus(&this.input.focus_handle(cx), cx);
                }))
                .child(
                    div()
                        .size(px(14.))
                        .rounded_full()
                        .bg(theme.text_muted)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon("x", 9., theme.bg_secondary)),
                )
        });
        let replace_open = self.replace_open;
        let replace_toggle = div()
            .id("search-toggle-replace")
            .flex_shrink_0()
            .w(px(28.))
            .h(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .cursor_pointer()
            .when(replace_open, |d| d.bg(active_wash))
            .hover(|s| s.bg(theme.bg_alt))
            .tooltip(tooltip("Toggle replace"))
            .on_click(cx.listener(|this, _, window, cx| {
                this.replace_open = !this.replace_open;
                if this.replace_open {
                    window.focus(&this.replace_input.focus_handle(cx), cx);
                } else {
                    window.focus(&this.input.focus_handle(cx), cx);
                }
                cx.notify();
            }))
            .child(icon(
                "arrow-left-right",
                ICON_SIZE,
                if replace_open {
                    theme.accent
                } else {
                    theme.text_muted
                },
            ));
        let settings_open = self.settings_open;
        let settings = div()
            .id("search-settings")
            .a11y_button("Search settings")
            .flex_shrink_0()
            .w(px(28.))
            .h(px(24.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .cursor_pointer()
            .when(settings_open, |d| d.bg(active_wash))
            .hover(|s| s.bg(theme.bg_alt))
            .tooltip(tooltip("Search settings"))
            .a11y_on_click(cx.listener(|this, _, _, cx| {
                this.settings_open = !this.settings_open;
                cx.notify();
            }))
            .child(icon(
                "sliders-horizontal",
                ICON_SIZE,
                if settings_open {
                    theme.accent
                } else {
                    theme.text_muted
                },
            ));
        div()
            .flex_shrink_0()
            .mx(px(12.))
            .mt(px(12.))
            .mb(px(8.))
            .h(px(30.))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.))
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h(px(30.))
                    .child(self.input.clone())
                    .child(
                        div()
                            .absolute()
                            .left(px(8.))
                            .top(px(0.))
                            .h(px(30.))
                            .flex()
                            .items_center()
                            .child(icon("search", ICON_SIZE, theme.text_muted)),
                    )
                    .child(
                        div()
                            .absolute()
                            .right(px(2.))
                            .top(px(0.))
                            .h(px(30.))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(2.))
                            .child(match_case)
                            .children(clear),
                    ),
            )
            .child(replace_toggle)
            .child(settings)
    }

    fn render_replace_row(&mut self, theme: &Theme, cx: &mut Context<Self>) -> Option<gpui::Div> {
        if !self.replace_open {
            return None;
        }
        let has_text = !self.replace_input.read(cx).text().is_empty();
        let pad = if has_text { 32. } else { 8. };
        self.replace_input
            .update(cx, |input, _| input.set_pad_right(px(pad)));
        let clear = has_text.then(|| {
            div()
                .id("search-replace-clear")
                .w(px(28.))
                .h(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .tooltip(tooltip("Clear replacement"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.replace_input
                        .update(cx, |input, cx| input.set_text("", cx));
                    window.focus(&this.replace_input.focus_handle(cx), cx);
                }))
                .child(
                    div()
                        .size(px(14.))
                        .rounded_full()
                        .bg(theme.text_muted)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon("x", 9., theme.bg_secondary)),
                )
        });

        let replace_all_btn = div()
            .id("search-replace-all")
            .a11y_button("Replace all in vault")
            .flex_shrink_0()
            .h(px(24.))
            .px(px(8.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(4.))
            .cursor_pointer()
            .bg(theme.bg_alt)
            .hover(|s| s.bg(theme.border))
            .tooltip(tooltip("Replace all in vault (Enter)"))
            .a11y_on_click(cx.listener(|this, _, _, cx| {
                this.replace_all(cx);
            }))
            .child(
                div()
                    .text_size(px(FONT_UI_SMALLER))
                    .text_color(theme.text)
                    .child("Replace all"),
            );

        Some(
            div()
                .flex_shrink_0()
                .mx(px(12.))
                .mb(px(8.))
                .h(px(30.))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.))
                .child(
                    div()
                        .relative()
                        .flex_1()
                        .min_w_0()
                        .h(px(30.))
                        .child(self.replace_input.clone())
                        .child(
                            div()
                                .absolute()
                                .left(px(8.))
                                .top(px(0.))
                                .h(px(30.))
                                .flex()
                                .items_center()
                                .child(icon("arrow-left-right", ICON_SIZE, theme.text_muted)),
                        )
                        .child(
                            div()
                                .absolute()
                                .right(px(2.))
                                .top(px(0.))
                                .h(px(30.))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(2.))
                                .children(clear),
                        ),
                )
                .child(replace_all_btn),
        )
    }

    /// `search-info-container`: the query as "Explain search terms" reads
    /// it, one line per node, children indented under their parent.
    fn render_explain(&self, theme: &Theme, cx: &App) -> Option<gpui::Div> {
        if !self.explain {
            return None;
        }
        let query = self.input.read(cx).text().trim().to_string();
        if query.is_empty() {
            return None;
        }
        let tree = match parse(&query) {
            Ok(t) => t,
            // * Past the nesting budget there is no tree to explain.
            Err(_) => return None,
        };
        let tree = if self.matching_case {
            Query::CaseSensitive(Box::new(tree))
        } else {
            tree
        };
        let lines: Vec<gpui::Div> = tree
            .explain()
            .lines()
            .map(|line| {
                let depth = (line.len() - line.trim_start().len()) / 2;
                div()
                    .pl(px(depth as f32 * 12.))
                    .child(SharedString::from(line.trim_start().to_string()))
            })
            .collect();
        Some(
            div()
                .flex_shrink_0()
                .px(px(16.))
                .pt(px(4.))
                .pb(px(8.))
                .flex()
                .flex_col()
                .text_size(px(FONT_UI_SMALLER))
                .line_height(relative(1.3))
                .text_color(theme.text_muted)
                .children(lines),
        )
    }

    /// `search-params`: the three toggles, 16 px in from the pane's edges.
    fn render_settings(&self, theme: &Theme, cx: &mut Context<Self>) -> Option<gpui::Div> {
        if !self.settings_open {
            return None;
        }
        let rows = [
            ("Collapse results", self.collapse_all, 0usize),
            ("Show more context", self.extra_context, 1),
            ("Explain search terms", self.explain, 2),
        ];
        Some(
            div()
                .flex_shrink_0()
                .mx(px(16.))
                .mt(px(4.))
                .mb(px(12.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .children(rows.into_iter().map(|(label, on, which)| {
                    div()
                        .h(px(19.))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(12.))
                        .child(
                            div()
                                .min_w_0()
                                .text_size(px(FONT_UI_SMALL))
                                .text_color(theme.text)
                                .whitespace_nowrap()
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(label),
                        )
                        .child(
                            toggle(("search-toggle", which), on, theme).on_click(cx.listener(
                                move |this, _, _, cx| match which {
                                    0 => this.set_collapse_all(!on, cx),
                                    1 => this.set_extra_context(!on, cx),
                                    _ => this.set_explain(!on, cx),
                                },
                            )),
                        )
                })),
        )
    }

    /// `search-results-info`: the count with its menu at the left, the sort
    /// order at the right, 8 px above the results.
    fn render_results_info(&mut self, theme: &Theme, cx: &mut Context<Self>) -> gpui::Div {
        let count = self.count_text(cx);
        let count_open = self.count_menu_open;
        let count_control = div()
            .id("search-count")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.))
            .px(px(6.))
            .py(px(4.))
            .rounded(px(4.))
            .cursor_pointer()
            .text_size(px(FONT_UI_SMALLER))
            .text_color(theme.text_muted)
            .when(count_open, |d| d.bg(theme.bg_alt))
            .hover(|s| s.bg(theme.bg_alt))
            .when(count.is_empty(), |d| d.invisible())
            .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                this.menu_at = event.position();
                this.count_menu_open = !this.count_menu_open;
                this.sort_menu_open = false;
                cx.notify();
            }))
            .child(div().whitespace_nowrap().child(count))
            .child(
                // * `more-options-icon`: the ellipsis in a filled disc.
                div()
                    .size(px(14.))
                    .rounded_full()
                    .bg(theme.text_muted)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon("ellipsis", 10., theme.bg_secondary)),
            );
        let sort_open = self.sort_menu_open;
        let sort_control = div()
            .id("search-sort")
            .a11y_button("Change sort order")
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.))
            .h(px(24.))
            .pl(px(10.))
            .pr(px(8.))
            .rounded(px(5.))
            .cursor_pointer()
            .text_size(px(FONT_UI_SMALLER))
            .text_color(theme.text_muted)
            .when(sort_open, |d| d.bg(theme.bg_alt))
            .hover(|s| s.bg(theme.bg_alt))
            .tooltip(tooltip("Change sort order"))
            .a11y_on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
                this.menu_at = event.position();
                this.sort_menu_open = !this.sort_menu_open;
                this.count_menu_open = false;
                cx.notify();
            }))
            .child(div().whitespace_nowrap().child(self.sort.label()))
            .child(icon("chevrons-up-down", 12., theme.text_muted));
        div()
            .flex_shrink_0()
            .px(px(12.))
            .pb(px(8.))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .relative()
                    .child(count_control)
                    .children(self.render_count_menu(theme, cx)),
            )
            .child(
                div()
                    .relative()
                    .child(sort_control)
                    .children(self.render_sort_menu(theme, cx)),
            )
    }

    /// The count's menu: Copy search results, Bookmark...
    fn render_count_menu(&self, theme: &Theme, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        if !self.count_menu_open {
            return None;
        }
        let items = [
            menu_item(
                "search-count-item",
                0,
                Some("copy"),
                "Copy search results",
                false,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.count_menu_open = false;
                cx.emit(SearchEvent::CopyResults(this.copy_entries()));
                cx.notify();
            })),
            menu_item(
                "search-count-item",
                1,
                Some("bookmark"),
                "Bookmark...",
                false,
                theme,
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.count_menu_open = false;
                let query = this.query(cx);
                cx.emit(SearchEvent::Bookmark(query));
                cx.notify();
            })),
        ];
        let list = menu("search-count-menu", theme)
            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.count_menu_open = false;
                cx.notify();
            }))
            .children(items);
        Some(
            deferred(
                anchored()
                    .position(self.menu_at)
                    .anchor(Anchor::TopLeft)
                    .snap_to_window_with_margin(px(8.))
                    .child(list),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }

    /// The sort control's list: the six orders in three pairs, a check
    /// against the one in force. Obsidian's is a native `<select>`; this
    /// is the nearest thing the shell draws.
    fn render_sort_menu(&self, theme: &Theme, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        if !self.sort_menu_open {
            return None;
        }
        let current = self.sort;
        let mut list =
            menu("search-sort-menu", theme).on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.sort_menu_open = false;
                cx.notify();
            }));
        for (ix, order) in SortOrder::ALL.into_iter().enumerate() {
            if ix > 0 && ix % 2 == 0 {
                list = list.child(div().my_1().h(px(1.)).bg(theme.border));
            }
            list = list.child(
                menu_item(
                    "search-sort-item",
                    ix,
                    None,
                    order.label(),
                    order == current,
                    theme,
                )
                .on_click(cx.listener(move |this, _, _, cx| this.set_sort(order, cx))),
            );
        }
        Some(
            deferred(
                anchored()
                    .position(self.menu_at)
                    .anchor(Anchor::TopRight)
                    .snap_to_window_with_margin(px(8.))
                    .child(list),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }

    /// The right-click context menu over a search result.
    fn render_menu(&self, theme: &Theme, cx: &mut Context<Self>) -> Option<gpui::AnyElement> {
        let m = self.context_menu.as_ref()?;
        let items = search_menu_items(&m.target);
        let mut list =
            menu("search-menu", theme).on_mouse_down_out(cx.listener(|this, _, _, cx| {
                this.close_menu(cx);
            }));
        for (ix, item) in items.into_iter().enumerate() {
            if ix > 0 {
                list = list.child(div().my_1().h(px(1.)).bg(theme.border));
            }
            list = list.child(
                div()
                    .id(("search-menu-item", ix))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_1()
                    .cursor_pointer()
                    .hover(|s| s.bg(theme.bg_alt))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.close_menu(cx);
                        cx.emit(item.event.clone());
                        cx.notify();
                    }))
                    .child(crate::assets::icon(item.icon, 16., theme.text_muted))
                    .child(item.label),
            );
        }
        Some(
            deferred(
                anchored()
                    .position(m.position)
                    .anchor(Anchor::TopLeft)
                    .snap_to_window_with_margin(px(8.))
                    .child(list),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }
}

impl Render for SearchPane {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>().clone();
        let search_row = self.render_search_row(&theme, cx);
        let replace_row = self.render_replace_row(&theme, cx);
        let explain = self.render_explain(&theme, cx);
        let settings = self.render_settings(&theme, cx);
        let info = self.render_results_info(&theme, cx);
        div()
            .flex()
            .flex_col()
            .size_full()
            .capture_action(cx.listener(Self::capture_left))
            .capture_action(cx.listener(Self::capture_right))
            .child(search_row)
            .children(replace_row)
            .children(explain)
            .children(settings)
            .child(info)
            .children(self.render_menu(&theme, cx))
            .child(
                // * `.search-result-container`: 12 px of padding; the list
                //   is virtualised since a match wraps to its own height.
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .w_full()
                    .px(px(CONTAINER_PAD))
                    .pt(px(CONTAINER_PAD))
                    .child(list(self.list.clone(), cx.processor(Self::render_row)).size_full()),
            )
    }
}

/// The keyboard's ring over a row: Obsidian's `has-focus`, 2 px of the
/// focus border inside the row's own radius. Drawn over the row rather
/// than as its border so arriving does not move the text.
fn focus_ring(radius: f32, theme: &Theme) -> gpui::Div {
    div()
        .absolute()
        .inset_0()
        .rounded(px(radius))
        .border_2()
        .border_color(theme.border_focus)
}

/// A settings toggle the size of Obsidian's `checkbox-container` in a
/// pane: 34 by 19, the knob 15, the track the accent when on.
pub(crate) fn toggle(
    id: (&'static str, usize),
    on: bool,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex_shrink_0()
        .relative()
        .w(px(34.))
        .h(px(19.))
        .rounded_full()
        .bg(if on { theme.accent } else { theme.tab_divider })
        .cursor_pointer()
        .child(
            div()
                .absolute()
                .top(px(2.))
                .left(px(if on { 17. } else { 2. }))
                .size(px(15.))
                .rounded_full()
                .bg(rgb(0xffffff)),
        )
}

/// A menu in the shape of Obsidian's: 8 px radius, a hairline border, 6 px
/// of padding around 13 px rows.
pub(crate) fn menu(id: &'static str, theme: &Theme) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .flex()
        .flex_col()
        .min_w(px(172.))
        .p(px(6.))
        .bg(theme.bg_secondary)
        .border_1()
        .border_color(theme.tab_divider)
        .rounded(px(8.))
        .shadow_lg()
        .text_size(px(FONT_UI_SMALL))
        .text_color(theme.text)
        // * Keeps a click on an item from reaching what is under it.
        .occlude()
}

/// One `menu-item`: a 16 px icon slot, the title, padded 4 by 8 with a 4
/// px radius; `checked` draws a check in the slot instead.
pub(crate) fn menu_item(
    prefix: &'static str,
    ix: usize,
    icon_name: Option<&'static str>,
    title: &'static str,
    checked: bool,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    let glyph: Option<gpui::Svg> = if checked {
        Some(icon("check", 14., theme.text_muted))
    } else {
        icon_name.map(|n| icon(n, ICON_SIZE, theme.text_muted))
    };
    div()
        .id((prefix, ix))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.))
        .px(px(8.))
        .py(px(4.))
        .rounded(px(4.))
        .cursor_pointer()
        .hover(|s| s.bg(theme.bg_alt))
        .child(
            div()
                .w(px(16.))
                .h(px(16.))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .children(glyph),
        )
        .child(div().whitespace_nowrap().child(title))
}

pub type Inputs = (
    Vec<String>,
    Vec<Range<usize>>,
    Vec<Range<usize>>,
    Vec<TaskLine>,
);

/// Per-file search inputs derived from the cache record: tags, block
/// ranges, section ranges and task lines.
pub fn inputs(meta: &CachedMetadata, text: &str) -> Inputs {
    let tags: Vec<String> = all_tags(meta)
        .into_iter()
        .map(|t| t.to_lowercase())
        .collect();
    let blocks: Vec<Range<usize>> = meta
        .sections
        .iter()
        .map(|s| s.position.start.offset..s.position.end.offset)
        .collect();
    let mut sections = Vec::new();
    let mut at = 0;
    for h in &meta.headings {
        let start = h.position.start.offset;
        if start > at {
            sections.push(at..start);
        }
        at = start;
    }
    sections.push(at..text.len());
    let tasks: Vec<TaskLine> = meta
        .list_items
        .iter()
        .filter_map(|item| {
            item.task.map(|c| TaskLine {
                range: item.position.start.offset..item.position.end.offset,
                done: c != ' ',
            })
        })
        .collect();
    (tags, blocks, sections, tasks)
}

/// Runs `search` over every note; results in file name order.
pub fn run_search(search: &Search, state: &VaultState) -> Vec<FileResult> {
    let cache = state.cache();
    let texts = state.texts();
    let times = state.file_index.read().unwrap_or_else(|e| e.into_inner());
    let files: Vec<(&str, &CachedMetadata)> = cache.files().collect();

    // * Term index: narrow the candidate set before the full matcher.
    //   Only simple AND queries over content terms use it; anything with
    //   `OR`, `NOT`, field scoping, or regex falls back to the full scan.
    let candidates: Option<HashSet<String>> = index_terms(search.query()).map(|terms| {
        let set: HashSet<String> = state
            .index
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .candidates(&terms.iter().map(|s| s.as_str()).collect::<Vec<&str>>())
            .into_iter()
            .collect();
        set
    });

    let files: Vec<(&str, &CachedMetadata)> = match &candidates {
        Some(paths) => files
            .into_iter()
            .filter(|(p, _)| paths.contains(*p))
            .collect(),
        None => files,
    };
    let mut results: Vec<FileResult> = files
        .par_iter()
        .filter_map(|(path, meta)| {
            let text: Arc<String> = match texts.get(*path).cloned() {
                Some(t) => t,
                None => match std::fs::read_to_string(state.root.join(path)) {
                    Ok(t) => Arc::new(t),
                    Err(_) => return None,
                },
            };
            let text_ref: &str = &text;
            // * A query over no tag, line, block, section or task never
            //   reads these vectors; building them for every candidate file
            //   was four allocations the match never looked at.
            let (tags, blocks, sections, tasks) = if search.uses_inputs() {
                let built = inputs(meta, text_ref);
                (built.0, built.1, built.2, built.3)
            } else {
                (Vec::new(), Vec::new(), Vec::new(), Vec::new())
            };
            let file = SearchFile {
                path,
                content: text_ref,
                tags: &tags,
                frontmatter: meta.frontmatter.as_ref(),
                blocks: &blocks,
                sections: &sections,
                tasks: &tasks,
                pages: &[],
            };
            let hits = search.matches(&file)?;
            let name = path
                .rsplit('/')
                .next()
                .unwrap_or(path)
                .trim_end_matches(".md");
            let (mtime, ctime) = times
                .get(*path)
                .map(|f| (f.mtime, f.ctime))
                .unwrap_or((0, 0));
            Some(FileResult {
                path: path.to_string(),
                name: name.to_string(),
                name_ranges: clamp(&hits.name, name.len()),
                path_ranges: hits.path.clone(),
                // * The preview is a full markdown render, which over a broad
                //   query would run for every one of eighteen thousand
                //   matches. Only the rows the sort puts on top get one; a
                //   row scrolled deep into the list reads without it.
                preview: String::new(),
                matches: match_lines(text_ref, &hits.content),
                hits: hits.content.clone(),
                mtime,
                ctime,
                text: None,
            })
        })
        .collect();
    // Canvases are searched too, card by card, the way Obsidian searches
    // one: their text is read from disk, the cache holds notes only.
    let (root, canvases): (std::path::PathBuf, Vec<(String, u64, u64)>) = {
        let vault = state.vault();
        let canvases = vault
            .files()
            .iter()
            .filter(|f| f.kind == FileKind::Canvas)
            .map(|f| (f.path.clone(), f.mtime, f.ctime))
            .collect();
        (vault.root().to_path_buf(), canvases)
    };
    results.par_extend(canvases.par_iter().filter_map(|(path, mtime, ctime)| {
        // The cards are cached by mtime: a repeat query re-parses nothing,
        // and a canvas changed on disk is re-read the next search.
        let cached = state
            .canvas_cards
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(path)
            .filter(|(at, _)| *at == *mtime)
            .map(|(_, cards)| Arc::clone(cards));
        let cards = match cached {
            Some(cards) => cards,
            None => {
                let json = std::fs::read_to_string(root.join(path)).ok()?;
                let cards = Arc::new(canvas_cards(&json));
                state
                    .canvas_cards
                    .write()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(path.clone(), (*mtime, Arc::clone(&cards)));
                cards
            }
        };
        canvas_result_from_cards(search, path, &cards, *mtime, *ctime)
    }));
    sort_results(&mut results, SortOrder::Alphabetical);
    // Previews for the rows that will actually be seen: the sort has spoken,
    // so the render work goes to the top of the list and nowhere else.
    for file in results.iter_mut().take(PREVIEW_LIMIT) {
        if file.text.is_some() {
            continue;
        }
        if let Some(text) = texts.get(&file.path) {
            file.preview = preview_of(text);
        }
    }
    results
}

/// The text cards of a canvas's JSON, in node order: what search matches.
fn canvas_cards(json: &str) -> Vec<String> {
    Canvas::from_json(json)
        .map(|canvas| {
            canvas
                .nodes
                .into_iter()
                .filter(|n| n.kind == NodeType::Text)
                .filter_map(|n| n.text)
                .collect()
        })
        .unwrap_or_default()
}

/// Searches a canvas the way Obsidian 1.15 does, for its tests: the file
/// itself with no content, and then each **text card** on its own.
#[cfg(test)]
pub fn canvas_result(
    search: &Search,
    path: &str,
    json: &str,
    mtime: u64,
    ctime: u64,
) -> Option<FileResult> {
    let cards = canvas_cards(json);
    canvas_result_from_cards(search, path, &cards, mtime, ctime)
}

fn canvas_result_from_cards(
    search: &Search,
    path: &str,
    cards: &[String],
    mtime: u64,
    ctime: u64,
) -> Option<FileResult> {
    let whole = SearchFile {
        path,
        content: "",
        tags: &[],
        frontmatter: None,
        blocks: &[],
        sections: &[],
        tasks: &[],
        pages: &[],
    };
    let named = search.matches(&whole);
    let mut text = String::new();
    let mut hits: Vec<Range<usize>> = Vec::new();
    let mut any_card = false;
    for card in cards {
        if !text.is_empty() {
            text.push('\n');
        }
        let base = text.len();
        text.push_str(card);
        let meta = silica_cache::index_markdown(card);
        let (tags, blocks, sections, tasks) = inputs(&meta, card);
        let file = SearchFile {
            path,
            content: card,
            tags: &tags,
            frontmatter: None,
            blocks: &blocks,
            sections: &sections,
            tasks: &tasks,
            pages: &[],
        };
        if let Some(found) = search.matches(&file) {
            any_card = true;
            hits.extend(found.content.iter().map(|r| r.start + base..r.end + base));
        }
    }
    if named.is_none() && !any_card {
        return None;
    }
    let name = path.rsplit('/').next().unwrap_or(path);
    let name_ranges = named
        .as_ref()
        .map_or_else(Vec::new, |n| clamp(&n.name, name.len()));
    let path_ranges = named.as_ref().map_or_else(Vec::new, |n| n.path.clone());
    Some(FileResult {
        path: path.to_string(),
        name: name.to_string(),
        name_ranges,
        path_ranges,
        preview: String::new(),
        matches: match_lines(&text, &hits),
        hits,
        mtime,
        ctime,
        text: Some(Arc::new(text)),
    })
}

/// Puts results in `order`. The name orders are Obsidian's alphabetical
/// collation (numeric, locale-aware) over a file list that is already in
/// full-path-descending order, which is what `getVault().getMarkdownFiles()`
/// returns, so a tie is broken by the path **descending**: a note in a folder
/// sorts ahead of a root note of the same name, and `notes/apple` ahead of
/// `apple.md` (see [[Specification#The search collation tie, explained]]).
/// Z to A swaps the basename groups only — inside a tie the order is
/// unchanged, so the reversal is of the name comparison alone. The time
/// orders sort by the time alone and are stable, so files sharing a time keep
/// the order they had — which is what Obsidian's rows did when the sort was
/// switched.
pub fn sort_results(results: &mut [FileResult], order: SortOrder) {
    let tie = |a: &FileResult, b: &FileResult| b.path.cmp(&a.path);
    match order {
        SortOrder::Alphabetical => {
            results.sort_by(|a, b| natural_cmp(&a.name, &b.name).then_with(|| tie(a, b)));
        }
        SortOrder::AlphabeticalReverse => {
            results.sort_by(|a, b| natural_cmp(&b.name, &a.name).then_with(|| tie(a, b)));
        }
        SortOrder::ByModifiedTime => results.sort_by_key(|r| std::cmp::Reverse(r.mtime)),
        SortOrder::ByModifiedTimeReverse => results.sort_by_key(|r| r.mtime),
        SortOrder::ByCreatedTime => results.sort_by_key(|r| std::cmp::Reverse(r.ctime)),
        SortOrder::ByCreatedTimeReverse => results.sort_by_key(|r| r.ctime),
    }
}

/// The matcher reports name hits against the base name with its extension;
/// the row shows the name without it, so a hit reaching into `.md` is cut
/// there and one that lies entirely inside it is dropped.
fn clamp(ranges: &[Range<usize>], len: usize) -> Vec<Range<usize>> {
    ranges
        .iter()
        .filter(|r| r.start < len)
        .map(|r| r.start..r.end.min(len))
        .collect()
}

/// Obsidian's `search-result-file-matched-text`: the highlight behind the
/// text, the weight unchanged; a match row's text brightens to the normal
/// colour under the highlight while the rest of the row stays muted.
fn highlights(
    ranges: &[Range<usize>],
    kind: Highlight,
    theme: &Theme,
) -> Vec<(Range<usize>, HighlightStyle)> {
    ranges
        .iter()
        .map(|r| {
            (
                r.clone(),
                HighlightStyle {
                    background_color: Some(theme.highlight_bg),
                    color: match kind {
                        Highlight::Name => None,
                        Highlight::Match => Some(theme.text),
                    },
                    ..HighlightStyle::default()
                },
            )
        })
        .collect()
}

/// Zero-based line of a byte offset, like Obsidian's `Pos`. `None` when the
/// offset no longer falls on a character boundary of the text, which a stale
/// result over a changed note can do.
fn line_number(text: &str, offset: usize) -> Option<usize> {
    text.get(..offset)
        .map(|before| before.matches('\n').count())
}

/// The link style of "Copy search results".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LinkStyle {
    #[default]
    None,
    Wikilink,
    Markdown,
}

impl LinkStyle {
    pub const ALL: [LinkStyle; 3] = [LinkStyle::None, LinkStyle::Wikilink, LinkStyle::Markdown];

    pub fn label(self) -> &'static str {
        match self {
            LinkStyle::None => "None",
            LinkStyle::Wikilink => "Wikilink",
            LinkStyle::Markdown => "Markdown link",
        }
    }
}

/// The list prefix of "Copy search results".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListPrefix {
    #[default]
    None,
    Dash,
    Asterisk,
    Numbered,
}

impl ListPrefix {
    pub const ALL: [ListPrefix; 4] = [
        ListPrefix::None,
        ListPrefix::Dash,
        ListPrefix::Asterisk,
        ListPrefix::Numbered,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ListPrefix::None => "None",
            ListPrefix::Dash => "Dash (-)",
            ListPrefix::Asterisk => "Asterisk (*)",
            ListPrefix::Numbered => "Numbered",
        }
    }
}

/// The text of the "Copy search results" modal: one line per file in list
/// order, joined by `\n` with no trailing newline. The name form is the
/// base name without extension, the path form the vault path with its
/// extension; a Markdown link's text is always the name and its target is
/// not percent-encoded. These are the 24 combinations the spec records.
pub fn copy_text(
    entries: &[CopyEntry],
    show_path: bool,
    link: LinkStyle,
    prefix: ListPrefix,
) -> String {
    entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let target = if show_path {
                e.path.as_str()
            } else {
                e.name.as_str()
            };
            let body = match link {
                LinkStyle::None => target.to_string(),
                LinkStyle::Wikilink => format!("[[{target}]]"),
                LinkStyle::Markdown => format!("[{}]({target})", e.name),
            };
            match prefix {
                ListPrefix::None => body,
                ListPrefix::Dash => format!("- {body}"),
                ListPrefix::Asterisk => format!("* {body}"),
                ListPrefix::Numbered => format!("{}. {body}", i + 1),
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn regex_for_query(query_str: &str, case_sensitive: bool) -> Option<regex::Regex> {
    let q = silica_search::parse(query_str).ok()?;
    find_regex_in_query(&q, case_sensitive)
}

fn find_regex_in_query(query: &Query, case_sensitive: bool) -> Option<regex::Regex> {
    match query {
        Query::Regex { pattern, flags } => {
            let ci = !case_sensitive || flags.contains('i');
            regex::RegexBuilder::new(pattern)
                .case_insensitive(ci)
                .multi_line(flags.contains('m'))
                .dot_matches_new_line(flags.contains('s'))
                .build()
                .ok()
        }
        Query::CaseSensitive(inner) => find_regex_in_query(inner, true),
        Query::CaseInsensitive(inner) => find_regex_in_query(inner, false),
        Query::All(children) | Query::Any(children) => children
            .iter()
            .find_map(|c| find_regex_in_query(c, case_sensitive)),
        Query::Field(_, inner) => find_regex_in_query(inner, case_sensitive),
        _ => None,
    }
}

pub fn apply_replacements(
    text: &str,
    hits: &[Range<usize>],
    re: Option<&regex::Regex>,
    replacement: &str,
) -> String {
    if hits.is_empty() {
        return text.to_string();
    }
    let mut sorted_hits: Vec<Range<usize>> = hits.to_vec();
    sorted_hits.sort_by_key(|r| (r.start, r.end));

    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for r in sorted_hits {
        if r.start < last || r.end < r.start || r.end > text.len() {
            continue;
        }
        if !text.is_char_boundary(r.start) || !text.is_char_boundary(r.end) {
            continue;
        }
        out.push_str(&text[last..r.start]);
        let rep = match re {
            Some(regex) => silica_text::find::replacement_for(
                text,
                &r,
                regex,
                silica_text::find::Options {
                    regex: true,
                    ..Default::default()
                },
                replacement,
            ),
            None => replacement.to_string(),
        };
        out.push_str(&rep);
        last = r.end;
    }
    if last < text.len() {
        out.push_str(&text[last..]);
    }
    out
}

fn preview_of(text: &str) -> String {
    let head: String = text.chars().take(2000).collect();
    if head.is_empty() {
        return String::new();
    }
    let doc = silica_markdown::parse(&head);
    let html = render_html(&doc);
    let mut out = String::new();
    html_to_text(&html, &mut out);
    let out = unescape_html(&collapse_ws(&out));
    if out.len() > PREVIEW_MAX {
        let cut = out
            .char_indices()
            .nth(PREVIEW_MAX)
            .map_or(out.len(), |(i, _)| i);
        format!("{}…", &out[..cut])
    } else {
        out
    }
}

/// Appends the visible text of `html` to `out`: markup between `<` and `>`
/// is dropped, everything else is kept as written.
fn html_to_text(html: &str, out: &mut String) {
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
}

/// Collapses every run of whitespace to a single space, skipping leading and
/// trailing whitespace, so the preview reads as a single line.
fn collapse_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last_space = true;
    for ch in s.chars() {
        if ch.is_whitespace() {
            last_space = true;
        } else {
            if last_space && !out.is_empty() {
                out.push(' ');
            }
            out.push(ch);
            last_space = false;
        }
    }
    out
}

/// Decodes the HTML entities the markdown renderer escapes in text, so the
/// preview shows `& < > "` rather than `&amp; &lt; &gt; &quot;`.
fn unescape_html(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "\'")
        .replace("&nbsp;", " ")
}
#[cfg(test)]
#[allow(clippy::single_range_in_vec_init)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn a_repeated_query_answers_from_the_cache() {
        let mut cache = SearchCache::default();
        assert!(cache.get("note", false).is_none());
        cache.insert("note", false, vec![result("A.md")]);
        let hit = cache.get("note", false);
        assert_eq!(hit.as_ref().map(|r| r.len()), Some(1));
        assert_eq!(
            hit.as_ref()
                .and_then(|r| r.first())
                .map(|f| f.path.as_str()),
            Some("A.md")
        );
        // * `matchingCase` is part of the key: the same text under the other
        //   case rule is a different search, never a hit.
        assert!(cache.get("note", true).is_none());
    }

    #[test]
    fn the_cache_keeps_newest_queries_and_forgets_older_ones() {
        let mut cache = SearchCache::default();
        for i in 0..SEARCH_CACHE_KEEP + 4 {
            cache.insert(&format!("q{i}"), false, vec![result("A.md")]);
        }
        assert!(cache.get("q0", false).is_none(), "oldest should be evicted");
        let newest = format!("q{}", SEARCH_CACHE_KEEP + 3);
        assert!(cache.get(&newest, false).is_some());
        let edge = format!("q{}", SEARCH_CACHE_KEEP - 1);
        assert!(cache.get(&edge, false).is_some());
    }

    #[test]
    fn clearing_the_cache_serves_nothing() {
        let mut cache = SearchCache::default();
        cache.insert("note", false, vec![result("A.md")]);
        cache.clear();
        assert!(cache.get("note", false).is_none());
    }

    fn result(path: &str) -> FileResult {
        let name = path
            .rsplit('/')
            .next()
            .unwrap_or(path)
            .trim_end_matches(".md");
        FileResult {
            path: path.to_string(),
            name: name.to_string(),
            name_ranges: Vec::new(),
            path_ranges: Vec::new(),
            preview: String::new(),
            matches: Vec::new(),
            hits: Vec::new(),
            mtime: 0,
            ctime: 0,
            text: None,
        }
    }

    /// A canvas of three text cards, a labelled group, a file card, a link
    /// card and a labelled edge, as Obsidian's canvas-search probe reads one.
    const BOARD: &str = r##"{"nodes":[
        {"id":"a1","type":"text","text":"First needle card.\n\nSecond line with needle and needle.\n\n## Heading needle\n\nUnder the heading #cardtag","x":0,"y":0,"width":300,"height":200},
        {"id":"a2","type":"text","text":"card two, nothing","x":400,"y":0,"width":250,"height":60},
        {"id":"a3","type":"text","text":"third Needle card","x":0,"y":300,"width":250,"height":60},
        {"id":"g1","type":"group","label":"needle group","x":-50,"y":-50,"width":800,"height":500},
        {"id":"f1","type":"file","file":"Plain.md","x":800,"y":0,"width":250,"height":60},
        {"id":"l1","type":"link","url":"https://example.com/needle","x":800,"y":300,"width":250,"height":60}],
        "edges":[{"id":"e1","fromNode":"a1","fromSide":"bottom","toNode":"a3","toSide":"top","label":"needle edge"}]}"##;

    fn canvas(query: &str, case: bool, path: &str, json: &str) -> Option<FileResult> {
        let tree = parse(query).ok()?;
        let tree = if case {
            Query::CaseSensitive(Box::new(tree))
        } else {
            tree
        };
        let search = Search::from_query(tree).expect("query compiles");
        canvas_result(&search, path, json, 0, 0)
    }

    #[test]
    fn a_canvas_is_searched_card_by_card() {
        // Every text card with the word, and the file itself for its name.
        let file = canvas("needle", false, "Board.canvas", BOARD).expect("the canvas matches");
        assert_eq!(file.name, "Board.canvas");
        // Group labels, file cards, link cards and edges are not searched.
        assert!(!file.text.as_ref().unwrap().contains("group"));
        assert!(!file.text.as_ref().unwrap().contains("example.com"));
        // A phrase stays inside one card: two cards with one word each
        // are not a match.
        assert!(canvas("first card two", false, "Board.canvas", BOARD).is_none());
        // Case-sensitive off by default, honoured when asked.
        assert!(canvas("NEEDLE", false, "Board.canvas", BOARD).is_some());
        assert!(canvas("NEEDLE", true, "Board.canvas", BOARD).is_none());
        // A canvas's card matches count nothing toward the result number.
        assert_eq!(file.results(), 0);
        // The row opens the canvas without an offset into the cards.
        assert_eq!(file.open_offset(7), None);
        assert_eq!(file.flair(), "");
        // A name hit alone keeps the canvas in the results.
        assert!(canvas("board", false, "Board.canvas", BOARD).is_some());
        // A canvas without the word at all is not there.
        assert!(canvas("missing-word", false, "Board.canvas", BOARD).is_none());
    }

    #[test]
    fn results_sort_the_way_obsidian_collates() {
        let mut results: Vec<FileResult> = ["Note 10.md", "9 needle.md", "Note 2.md", "_needle.md"]
            .iter()
            .map(|p| result(p))
            .collect();
        sort_results(&mut results, SortOrder::Alphabetical);
        let names: Vec<&str> = results.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["_needle", "9 needle", "Note 2", "Note 10"]);
        sort_results(&mut results, SortOrder::AlphabeticalReverse);
        let names: Vec<&str> = results.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["Note 10", "Note 2", "9 needle", "_needle"]);
        // * Same basename: the tie is the full path descending, so a note in a
        //   folder comes ahead of a root note of the same name. This is the
        //   probe's own eight-`apple` case and its observed order.
        let paths = [
            "zzz/apple.md",
            "z/apple.md",
            "m/n/apple.md",
            "m/apple.md",
            "apple.md",
            "a/b/c/apple.md",
            "a/apple.md",
            "APPLE.md",
        ];
        let mut same: Vec<FileResult> = paths.iter().map(|p| result(p)).collect();
        same.sort_by(|x, y| x.path.cmp(&y.path));
        sort_results(&mut same, SortOrder::Alphabetical);
        let order: Vec<&str> = same.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(order, paths);
        let mut mixed: Vec<FileResult> = ["notes/b.md", "b.md", "notes/a.md", "a.md"]
            .iter()
            .map(|p| result(p))
            .collect();
        sort_results(&mut mixed, SortOrder::AlphabeticalReverse);
        let order: Vec<&str> = mixed.iter().map(|r| r.path.as_str()).collect();
        assert_eq!(order, vec!["notes/b.md", "b.md", "notes/a.md", "a.md"]);
    }

    #[test]
    fn time_orders_keep_the_order_of_a_tie() {
        // * The probe: created time put nine files in one group, and inside
        //   it the rows kept the order they had before the switch.
        let mut results: Vec<FileResult> = ["c.md", "a.md", "b.md", "d.md"]
            .iter()
            .map(|p| result(p))
            .collect();
        for (i, r) in results.iter_mut().enumerate() {
            r.mtime = 100 - i as u64;
            r.ctime = if r.name == "d" { 1 } else { 5 };
        }
        sort_results(&mut results, SortOrder::ByModifiedTimeReverse);
        let names: Vec<&str> = results.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["d", "b", "a", "c"]);
        sort_results(&mut results, SortOrder::ByCreatedTime);
        let names: Vec<&str> = results.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["b", "a", "c", "d"], "the tie keeps its order");
        sort_results(&mut results, SortOrder::ByCreatedTimeReverse);
        let names: Vec<&str> = results.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["d", "b", "a", "c"]);
    }

    #[test]
    fn name_hits_are_cut_at_the_extension_and_counted_once() {
        // * Ranges are against "Needle.md", the row shows "Needle".
        assert_eq!(clamp(&[0..6], 6), vec![0..6]);
        assert_eq!(clamp(&[4..9], 6), vec![4..6], "a hit over `.md` is cut");
        assert!(
            clamp(&[6..9], 6).is_empty(),
            "a hit inside `.md` is dropped"
        );
        let mut file = result("Needle.md");
        assert_eq!(file.results(), 0);
        file.name_ranges = vec![0..6];
        assert_eq!(file.results(), 1, "a name hit counts as one result");
        file.matches = vec![MatchLine {
            offset: 0,
            snippet: "needle".into(),
            ranges: vec![0..6],
        }];
        file.hits = vec![0..6];
        assert_eq!(file.results(), 2);
        assert_eq!(file.flair(), "1");
        // Two occurrences on one match line read "2" and count twice.
        file.matches[0].ranges.push(10..16);
        file.hits.push(10..16);
        assert_eq!(file.results(), 3);
        assert_eq!(file.flair(), "2");
        // * A `path:` hit adds its own hits and the name's again to the
        // * total, and to the number beside the name.
        file.path_ranges = vec![7..13];
        assert_eq!(file.results(), 5);
        assert_eq!(file.flair(), "4");
    }

    #[test]
    fn copy_text_matches_the_24_observed_forms() {
        let entries = vec![
            CopyEntry {
                path: "apple.md".into(),
                name: "apple".into(),
            },
            CopyEntry {
                path: "Apple Pie.md".into(),
                name: "Apple Pie".into(),
            },
            CopyEntry {
                path: "notes/banana.md".into(),
                name: "banana".into(),
            },
            CopyEntry {
                path: "mango.md".into(),
                name: "mango".into(),
            },
        ];
        let line = |show_path, link, prefix| {
            copy_text(&entries, show_path, link, prefix)
                .lines()
                .nth(2)
                .unwrap()
                .to_string()
        };
        assert_eq!(line(false, LinkStyle::None, ListPrefix::None), "banana");
        assert_eq!(
            line(false, LinkStyle::Wikilink, ListPrefix::None),
            "[[banana]]"
        );
        assert_eq!(
            line(false, LinkStyle::Markdown, ListPrefix::None),
            "[banana](banana)"
        );
        assert_eq!(
            line(true, LinkStyle::None, ListPrefix::None),
            "notes/banana.md"
        );
        assert_eq!(
            line(true, LinkStyle::Wikilink, ListPrefix::None),
            "[[notes/banana.md]]"
        );
        assert_eq!(
            line(true, LinkStyle::Markdown, ListPrefix::None),
            "[banana](notes/banana.md)"
        );
        assert_eq!(line(false, LinkStyle::None, ListPrefix::Dash), "- banana");
        assert_eq!(
            line(false, LinkStyle::None, ListPrefix::Asterisk),
            "* banana"
        );
        assert_eq!(
            copy_text(&entries, true, LinkStyle::Markdown, ListPrefix::Numbered),
            "1. [apple](apple.md)\n2. [Apple Pie](Apple Pie.md)\n3. [banana](notes/banana.md)\n4. [mango](mango.md)",
            "the bytes the probe read off the clipboard"
        );
    }

    #[test]
    fn test_apply_replacements_plain() {
        let text = "hello world, hello universe";
        let hits = vec![0..5, 13..18];
        let result = apply_replacements(text, &hits, None, "hi");
        assert_eq!(result, "hi world, hi universe");
    }

    #[test]
    fn test_apply_replacements_regex_captures() {
        let text = "item: 123, item: 456";
        let re = regex::Regex::new(r"item: (\d+)").unwrap();
        let hits = vec![0..9, 11..20];
        let result = apply_replacements(text, &hits, Some(&re), "id($1)");
        assert_eq!(result, "id(123), id(456)");
    }

    #[test]
    fn test_regex_for_query_parser() {
        let re = regex_for_query("/foo.*bar/i", false).expect("regex should parse");
        assert!(re.is_match("FOO-TEST-BAR"));
        assert!(regex_for_query("plain search", false).is_none());
    }

    /// Issue #44's reproducer vault. Every query the term index cannot
    /// answer must fall through to the matcher and return what the
    /// matcher matches — the pre-filter previously answered zero for all
    /// of these shapes.
    #[test]
    fn search_falls_back_to_the_matcher_for_queries_the_index_cannot_answer() {
        let vault = tempfile::tempdir().unwrap();
        std::fs::write(
            vault.path().join("plain.md"),
            "cafe spelled plain ascii here\n",
        )
        .unwrap();
        std::fs::write(vault.path().join("accent.md"), "a note about café only\n").unwrap();
        std::fs::write(vault.path().join("caps.md"), "CAFE IN CAPS\n").unwrap();
        let state = VaultState::load(&vault.path().to_path_buf()).unwrap();

        // * Case and accents fold on both sides of the pre-filter, so
        //   every spelling finds all three notes, the way `cafe` did.
        for query in ["cafe", "café", "CAFÉ"] {
            assert_eq!(
                search_paths(&state, query, false),
                vec!["accent.md", "caps.md", "plain.md"],
                "query {query:?} must match all three notes"
            );
        }
        // * A regex-only query, a single-character term and a phrase
        //   were all refused before, so none of them ran the matcher.
        assert_eq!(
            search_paths(&state, "/caf/", false),
            vec!["accent.md", "caps.md", "plain.md"],
            "regex-only query must fall back"
        );
        assert_eq!(
            search_paths(&state, "a", false),
            vec!["accent.md", "caps.md", "plain.md"],
            "single-character term must fall back"
        );
        // * A name-only match is not in the text at all, so the index
        //   cannot answer it from content terms.
        assert_eq!(
            search_paths(&state, "accent", false),
            vec!["accent.md"],
            "a file-name match must fall back"
        );
        // * Match case scopes the query; the matcher still folds, so
        //   `cafe` matches the folded `café` but not `CAFE`.
        assert_eq!(
            search_paths(&state, "match-case:cafe", true),
            vec!["accent.md", "plain.md"],
            "match-case must fall back, not answer zero"
        );
        assert_eq!(
            search_paths(&state, "match-case:CAFE", true),
            vec!["caps.md"],
            "match-case must fall back, not answer zero"
        );
        // * Negation always fell back; the count stays a fallback count.
        assert_eq!(search_paths(&state, "-cafe", false).len(), 0);
    }

    /// Issue #44's reproducer queries over the committed dogfood vault,
    /// `docs/silica` itself.
    #[test]
    fn search_falls_back_on_the_dogfood_vault_queries() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/silica");
        let state = VaultState::load(&root).unwrap();

        // * The issue recorded `silica` -> 7; the claims below hold for
        //   whatever the committed vault answers, as parity and non-zero.
        let lower = search_paths(&state, "silica", false);
        assert!(!lower.is_empty(), "the vault holds Silica notes");
        assert_eq!(
            search_paths(&state, "Silica", false),
            lower,
            "case must not change the result set"
        );
        assert_eq!(
            search_paths(&state, "/silica/", false),
            lower,
            "regex-only query must match what the term matches"
        );
        assert_eq!(
            search_paths(&state, "\"silica\"", false),
            lower,
            "phrase query must match what the term matches"
        );
        assert!(
            !search_paths(&state, "[tags]", false).is_empty(),
            "property-only query must fall back"
        );
        assert!(
            !search_paths(&state, "a", false).is_empty(),
            "single-character term must fall back"
        );
        // * Match case scopes the query: the sensitive count is its own,
        //   and it is not zero.
        let sensitive = search_paths(&state, "match-case:silica", true);
        assert!(!sensitive.is_empty(), "match-case must fall back");
        assert!(
            sensitive.iter().all(|p| lower.contains(p)),
            "case-sensitive matches are a subset of the case-insensitive ones"
        );
        // * The refusal path kept working before the fix and must now.
        assert_eq!(search_paths(&state, "-silica", false).len(), 1);
    }

    /// The result paths of one search, sorted; `run_search` already
    /// returns them in collation order.
    fn search_paths(state: &VaultState, query: &str, match_case: bool) -> Vec<String> {
        let mut tree = parse(query).expect("inside the depth budget");
        if match_case {
            tree = Query::CaseSensitive(Box::new(tree));
        }
        let search = Search::from_query(tree).expect("query compiles");
        let mut paths: Vec<String> = run_search(&search, state)
            .into_iter()
            .map(|f| f.path)
            .collect();
        paths.sort();
        paths
    }
}
