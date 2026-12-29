# Changelog

## [1.1.1] - 2026-12-29

### feat(release): AppImage update metadata and .zsync

- The AppImage's desktop entry carries `X-AppImage-Homepage`, `X-AppImage-Name`, `X-AppImage-Version` (from the build's version at build time), `X-AppImage-Arch` and `X-AppImage-UpdateURL`, so AppImage managers such as AppManager identify the app and see new versions.
- `appimagetool -u` embeds `gh-releases-zsync|lw-xiong|Silica|latest|silica-*-x86_64.AppImage.zsync` in the `.upd_info` section and `zsyncmake` writes `silica-<version>-x86_64.AppImage.zsync` beside the AppImage; the release workflow installs `zsync` and attaches the `.zsync` asset.

### docs(site): the 1.1.0 asset sizes and published release

- The download and home pages carry the 1.1.0 archives' sizes (Linux 28 MB, AppImage 27 MB, Windows 20 MB, macOS 20 MB) and the Releases page lists 1.1.0 as current with rows for 1.0.1, 1.0.0 and 0.9.64.

## [1.1.0] - 2026-12-29

### feat(a11y): accessibility tree descriptions for Silica's drawn controls

- New `a11y` module: the `Accessible` trait gives id'd elements AccessKit roles, names and states — buttons, toggles, check boxes, switches, tabs, lists, trees, text fields, dialogs, sliders and combo boxes — plus `tree_report` for the control socket.
- Wired: tab strip tabs (`a11y_tab`, position and selection), sidebar toggles (`a11y_toggle_button` with `sidebar_toggle_name`), ribbon and vault-profile icon buttons (`a11y_button`, named by their command), tab close / new tab, and the presentation's close and previous/next arrows.
- Settings rows: toggles are `a11y_switch` (row title, description, on), dropdown buttons `a11y_button`, row buttons `a11y_row_button` with `settings-button-*` ids; those three answer a client click through `a11y_on_click` wherever they are in the scrolled view.
- Settings nav is a tab list (`a11y_tab_list`, each tab `a11y_tab` with its place among Options + plugin tabs); command palette rows are `a11y_list_item` items that answer client clicks through `a11y_on_click`.
- Batch two: quick-switcher, prompt, chooser and suggestion rows are list items with client-click handlers; prompt buttons are named; explorer rows are tree items (level, folder expanded state, active) with the context menu items as named buttons; task dashboard rows are list items; search's file rows, match-case toggle, clear, settings, replace-all and sort controls are named.
- Batch three: bookmark rows are tree items (Remove is a named button), vault list rows, options, menu items and choice buttons are named, and search match rows and their "Show more context" chevrons are named.
- The control socket answers `a11y_tree` (with optional `raw` and `window`): the accessibility tree gpui last handed the platform, reported through `a11y::tree_report`, and listed in the control protocol's method table.
- Side panes: dock tabs are named toggle buttons, pane header nav buttons (`Collapse results`, `Show more context`, `Change sort order`, `Show search filter`) are named, the right dock's tab strip is a tab list, and the backlinks/outgoing panes' sections, group chevrons, matches, `Link`, `Link this file` chips and sort menu items are named with `a11y_on_click`. Modals carry a dialog role named per modal (Quick switcher, Command palette, Prompt, Choose, Copy results, Settings).
- Settings text rows show as named text inputs (`a11y_field_face`: row title, description, value, placeholder) that open on a client click; bookmark header buttons are named; canvas controls, card-menu buttons, colour swatches and the canvas context menus are named with `a11y_on_click`.
- The file explorer's list is a tree (`explorer-list`, `a11y_tree`), with its rows as tree items.
- `TextInput` can be named (`set_a11y_name`): its root becomes a TextInput node with the field's name, value and placeholder. The open setting field is named by its config key.
- Every `TextInput` with a placeholder is named by it for assistive technology (Find, Search…, Select a command…, Find or create a note…), carrying its text as value.

### feat(release): ship a Linux AppImage

- `tools/appimage/build.sh` wraps the release binary, the desktop entry and the icon theme into one portable `silica-<version>-x86_64.AppImage`: `AppRun` execs `usr/bin/silica`, the root holds `silica.desktop`, `silica.png`/`.DirIcon`, `usr/share/icons/hicolor` carries every cut icon, and `silica-mcp`, `silica-llm-mcp` and `silica-bench` ride along when the build produced them.
- The script uses `appimagetool` from `$APPIMAGETOOL`, `PATH`, or downloads the continuous release into `$XDG_CACHE_HOME/silica-appimagetool`, extracting it when FUSE is absent; `just appimage` builds into `dist/`.
- The release workflow runs the script on the Linux job and attaches the AppImage and its `.sha256` beside the `.tar.gz`; the manual (`docs/install`) and download page mention it. The AppImage does not bundle glibc or the desktop libraries (Wayland/X11, xkbcommon, OpenSSL, ALSA, Vulkan driver) the binary links against.

### fix(audio): an audio embed plays its own file, not the one loaded before

- One global player served every `![[x.mp3]]` embed: clicking a second embed toggled the first file instead of loading the new one, and every embed showed the playing state of whichever file was loaded.
- The player now remembers its file: clicking the loaded file toggles play/pause, clicking another loads that file; the play glyph shows only on the embed whose file is playing.

### fix(canvas): a new connection attaches to the target side facing its source

- Releasing a connector drag on the middle of another card picked the target side from the drop point alone, so a drop on the centre of a card to the right of the source attached to its right side and the edge wrapped around/over the card.
- The target end now uses the side of the target facing the source anchor, so an edge leaves the chosen side and arrives at the near side of the target.

### fix(canvas): the edge being drawn ends at the pointer, not beside it

- While dragging a connector the preview curve used the opposite side's normal at the free end too, bending the line into an S shape that swung over neighbouring cards.
- The preview now leaves along the dragged side's normal and ends straight at the pointer (`edge_preview` in `silica-canvas`).

### fix(canvas): a selected card's resize handles win over the connector dots

- On a selected card the four side-midpoint resize handles and the four connector dots sit on the same points, and the connector check ran first — dragging any side of a selected card drew an edge instead of resizing it (only the corners resized).
- Handles are now checked first, and the connector dot is skipped for the single selected card, so a selected card resizes from all eight handles and an unselected hovered card still connects from its dots.

### chore: per-change fragments in `.changes/`

- Every change now lands with a `.changes/<slug>.md` fragment (the release-note entry for that change) instead of hand-editing a changelog; `scripts/changes-merge.sh <version>` folds them into `CHANGELOG.md` at release and `--notes` prints the markdown for a release body.
- The rule is in `CONTRIBUTING.md` and `CLAUDE.md`; format in `.changes/README.md`.

### fix(ci): clear the release-gate clippy errors and dependency advisories

- Removed the two no-op `.clone()` calls in `settings_render.rs` and `workspace/render.rs` that clippy rejects on copy references.
- Upgraded `zbus` to 5.19.1 and 6.9.0 (RUSTSEC-2026-0724) and `rquickjs` to 0.15.0 (RUSTSEC-2026-0709); the plugin host drains promise jobs through `Ctx::drain_jobs`, which replaces the removed `Runtime::execute_pending_job` loop.

### feat: highlight fenced code in the reading view and the editor

- `silica-highlight` existed as a crate but nothing in the app depended on it — code blocks were drawn as plain text. The reading view now paints `RBlock::Code` through `code_text` with the `--code-*` theme colours, and Live Preview/Source paint fenced block lines from per-line `CodeRun`s computed in the same parse as the highlights.
- `fit_runs` moves every run end back onto a character boundary of the line text before shaping, closing a Windows panic when stale spans of another text ended inside a multibyte character.

### fix(config): an empty config file reads as missing and takes a write

- A zero-byte or whitespace-only `.obsidian/*.json` (left by a crash or a tool) was parsed as JSON and failed: reads errored and writes refused as unparseable.
- `Vault::read_config` now returns `None` for an empty body (after the BOM), and `write_config` treats it as a fresh file — keeping a byte order mark if the empty file carried one.

### fix: open media with a real file:// URI on every platform

- The system-player fallback and "open with default app" built `file://{path}` by hand: unescaped spaces and `#`, and on Windows backslashes and no leading slash (`file://C:\...`), so the OS could not open the file.
- A shared `workspace::file_url` builds `file:///C:/...` / `file:///home/...` with percent-encoding for every caller (video card, video fallback, canvas cards, open-with-default-app).

### feat(ui): move to gpui 0.3.0 — AccessKit in the dependency tree

- `gpui`, `gpui_platform` and `gpui_http_client` (as `http_client`) now come from the 0.3.0 releases instead of the old pinned git commit; `accesskit` is a workspace dependency.
- Window opening is a task in 0.3 (`open_window` returns `Task<Result<WindowHandle>>`): the main window opens from a spawned task and the rest of startup runs in it; Help, Vaults, Quick Capture, Task Dashboard and popouts return their tasks and the workspace awaits them before storing the handle.
- `IntoElement` is blanket-implemented for `Element`: the hand-written impls for `Scaled`, `EditorElement`, `FormulaElement`, `Overlay`, `frame::Frame` and `pages::Pages` are gone.
- Runtime bindings go through `KeyBinding::load` (the dynamic keymap API) since `KeyBinding::new` now takes `&'static str`; runtime keystrokes go through `Keystroke::parse_with_os`.
- `ScrollWheelEvent` → `ScrollEvent` (adds `source`), `on_scroll_wheel` → `on_scroll`, `PlatformInput::ScrollWheel` → `Scroll`, `BoxShadow::inset`, `flex_shrink` takes its factor, `paint_image` takes the image bounds, `WindowTextSystem` is `Rc` in the window.

### feat(highlight): the grammar registry's long tail and the tokenizer hooks

- The highlighter covered 80 languages; the long tail of 101 more Prism grammars and the hooks for markup-templating/XQuery languages are ported here (181 language modules, engine keeping empty tokens, HTML entity titles).
- The registry grows by 101 grammars under an MIT-licensed grammar set, gains `resolve`, and the eight existing grammars pick up their upstream fixes.

### feat(workspace): a new note opens with its title field focused instead of the rename prompt

- `file-explorer:new-file` used to open the "Rename file" prompt on the fresh `Untitled.md`. A new note now opens the view-header title in place, its stem selected and the keyboard in it (`Workspace::enter_view_title`), and falls back to the rename prompt only when the header is hidden (`showViewHeader` off) or the note failed to open.
- Typing a name and pressing Enter commits through the same path the header click uses (`commit_title` → `rename_with_links`).

### feat(plugins): Restricted mode — community plugins wait for a yes on this machine

- Whether a vault's community plugins may run is kept outside the vault in `restricted-mode.json` under Silica's config folder (canonical vault path → allowed). No answer means restricted: on by default.
- `silica-plugins::live::ensure` takes `restricted`; when on it keys as its own set, drops loaded compatibility hosts and loads none, so plugin commands, post-processors and code-block processors stop running. `VaultState` holds the flag (`restricted()`, `set_restricted()`).
- Settings → Community plugins gains a **Restricted mode** row with **Exit Restricted mode** / **Turn on Restricted mode**; the workspace records the answer, reloads hosts and reports it.

---
type: feature
---

Right-to-left text. `silica-text::bidi` decides each line's direction from its first strong character (carrying the nearest line above's, else `rightToLeft`). The editor shapes lines that run right to left through `crates/silica/src/rtl.rs` (`RtlRows`): rows break in logical order, each row is shaped and right-aligned, and the caret, clicks, selection and links go through `VisualRow`; code-block lines stay left to right. The reading view renders a right-to-left `RichText` with `RtlText`, which lays out its rows right-aligned, washes run backgrounds and selection from the rows, and hit-tests links through `RtlLayout`.

### fix(search): count every occurrence, not every match line

- A note's result count added one per match *line*, where Obsidian counts every occurrence in the text; the number beside the file name now also shows occurrences, and is empty for a note matched by name alone (it showed `0`).
- `FileResult::results()` sums `hits.len()` (occurrences) plus each name hit (`name_ranges.len()`), and `flair()` reads `hits.len()`.

### feat(search): count and highlight `path:` hits

- A `path:` term matched the file but its ranges were dropped by the matcher: `MatchSet` gains `path`, mapped back from the folded path.
- The result total adds each path hit and the name hits a second time, the number beside the file name counts path hits, and `FileResult` keeps `path_ranges` for them.

### feat(slides): the Slides core plugin — `slides:start` presents the note

- The `slides` core plugin registered its id and command but drew nothing; `slides:start` now opens the active note as a presentation over the whole window: the reading view's model cut at top-level `---` breaks, each slide on a 960 × 700 stage scaled to the window (96%), rendered by the reading-view renderer with the slide's body size and the slide colours/dark ground.
- Keys: right/space/pagedown/down/`n`/`l` next, left/pageup/up/`p`/`h` previous, Home/End first/last, `f` fullscreen, `b`/`.` blackout overlay (next key restores), Escape or the close button exits and hands focus back. Nothing is written; the control socket's `state` carries `slides {path, slide, slides, paused}`.
- The slide view reuses the reading-view renderer (no separate slide metrics; arrows use `arrow-left`/`arrow-right`).

### feat(theme): read the `--code-*` token colours

- `Theme` carried only `code_bg`; the eleven `--code-*` colours a highlighted code block paints tokens with are now resolved from the default cascade (`code_defaults`) and overridable by a CSS theme's own declarations.

### fix(video): keep the audio output stream alive while a video plays

- The video player's `rodio::OutputStream` was bound to `_stream` inside the match arm, so it dropped immediately after the sink was created and the soundtrack never played.
- The stream is now held beside the sink for the whole play loop and dropped after it.

### chore(video): use `then_some` for the frame-rate parse

- Clippy 1.101 rejects `bool::then(|| ...)` here as an unnecessary lazy closure; the division is a plain float op, so `then_some` says the same thing.
