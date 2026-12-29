<p align="center">
  <img src="docs/img/silica-logo.png" alt="Silica" width="220" height="220">
</p>

<h1 align="center">Silica</h1>

<p align="center"><strong>Your vault. Your files. No import, no conversion.</strong></p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/100%25-Rust-E8590C?style=flat-square&logo=rust&logoColor=white">
  <img alt="Linux, Windows, macOS" src="https://img.shields.io/badge/Linux%20%7C%20Windows%20%7C%20macOS-2b2b2b?style=flat-square">
  <img alt="MIT" src="https://img.shields.io/badge/license-MIT-2b2b2b?style=flat-square">
  <img alt="Android companion" src="https://img.shields.io/badge/Android-companion-3ddc84?style=flat-square">
  <img alt="release v1.1.1" src="https://img.shields.io/badge/status-release%20v1.1.1-E8590C?style=flat-square">
  <a href="https://app.codspeed.io/lw-xiong/Silica?utm_source=badge"><img src="https://img.shields.io/endpoint?url=https://codspeed.io/badge.json" alt="CodSpeed"/></a>
</p>

<p align="center">
  <a href="#android-companion">Android companion</a> ·
  <a href="#lan-direct-sync">LAN Direct sync</a> ·
  <a href="#benchmarks">Benchmarks</a> ·
  <a href="#crates">Crates</a> ·
  <a href="#running-it">Running it</a> ·
  <a href="#documentation">Documentation</a>
</p>

Silica is a free, open-source (MIT) **native Rust alternative to Obsidian with direct
vault compatibility**: a desktop knowledge base written in Rust on GPUI that opens an
Obsidian vault exactly as it sits on disk — the same `.obsidian` configuration, the same
Markdown dialect, the same `.canvas` and `.base` files — with nothing imported or
converted. The vault folder is the only source of truth. Silica is an independent,
clean-room implementation and is not affiliated with Obsidian.

**Status:** actively maintained — latest release [v1.1.1](https://github.com/lw-xiong/Silica/releases/latest) (December 2026), with frequent commits and tagged releases.

<p align="center">
  <img src="docs/img/app/workspace.png" alt="Silica workspace" width="760">
</p>

## Highlights

**Reading and editing**

- Live Preview and Source mode with find/replace, multiple cursors,
  auto-pairing, collapsible headings and lists, and autosave. The caret blinks
  on CodeMirror's cycle; `vimMode` in `app.json` turns on a full Vim key
  engine — modes, counts, motions, operators, text objects, registers,
  search and repeat. A heading row is sized in Source mode as Live Preview
  sizes it, and a code fence's flair carries the name a running Obsidian
  gives it.
- Obsidian's five development phases have landed, including plugins.
  `silica-markdown` passes all 652 CommonMark spec examples plus the GitHub
  extensions Obsidian uses; reading-view HTML matches Obsidian on 1,008 of
  1,009 corpus notes.
- Live Preview renders task boxes, raw `<table>` blocks and inline HTML like
  the reading view; the cursor line reveals the source underneath.
- Editable typed frontmatter properties table that rewrites only changed lines.
- Syntax highlighting in 180+ languages via a Prism-compatible highlighter
  (`silica-highlight`), Hunspell spellcheck with suggestions, rich-text paste
  converted to Markdown the way Obsidian writes it.

**Navigation and workspace**

- Three-pane shell: Files, reading view, right-dock panes (Backlinks, Outgoing
  links, Tags, All properties, Outline, Graph, Flashcards, AI chat, Footnotes,
  File recovery).
- Tabs and split groups; linked tabs follow each other to the opened file;
  `workspace.json` records and restores named layouts.
- Search with grouping, sorting, copy, term-index pre-filter and in-note
  replace (~10 ms across 20,000 notes); canvases match card by card; quick
  switcher, graph (full screen and side pane), command palette.
- 322 command ids and default hotkeys; a vault's `hotkeys.json`
  applies unchanged. Settings modal writes.

**Formats, embeds and media**

- `.canvas` (JSON Canvas 1.0) with viewport, edges, selection and undo —
  and Align, Arrange and Distribute over the selection.
- `.pdf` in a native viewer: toolbar, sidebar, find bar, full-text indexing.
- `$…$` and `$$…$$` TeX math typeset through a pure-Rust KaTeX-compatible
  engine (`silica-math`); Mermaid diagrams through a pure-Rust engine.
- Audio/video embeds, microphone voice notes into the attachments folder,
  remote images over HTTP, inline link preview on Ctrl+hover, drag-to-move
  files and folders, clipboard/dropped files saved to the attachments folder.

**Vault tooling**

- File-explorer menu: three-way **Merge entire file** (conflict blocks written
  as `<<<<<<<`/`=======`/`>>>>>>>`), version history (last 30 snapshots per
  note in `.obsidian/.silica-versions/`, restores land unsaved), open in new
  window, show in system explorer, make a copy.
- Note composer settings: extraction `link`/`embed`/`none`, template location
  with `{{fromTitle}}`, `{{newTitle}}`, `{{date:FORMAT}}`, `{{content}}`,
  confirm-merge; frontmatter blending and link rewriting.
- Flashcards (`#flashcard`, SM-2, `.silica-flashcards.json`); local AI chat
  against an OpenAI-compatible endpoint (`SILICA_AI_URL`, `SILICA_AI_MODEL`,
  `SILICA_AI_KEY` — key kept in memory).
- `silica:export-site` — the whole vault as a static site; `workspace:export-pdf`.
- Installed plugins in `.obsidian/plugins/` are classified native /
  compatible / refused; compatible ones run in a per-plugin QuickJS host.

**Automation**

- `--control <socket>`: newline-delimited JSON on a Unix socket — open notes,
  run command ids, send keys/clicks, read back window state.
- Two MCP servers ship in the workspace: `silica-mcp` (drives the app over the
  control socket) and `silica-llm-mcp` (`llm_digest`, `llm_generate`,
  `llm_models` against a local OpenAI-compatible model).
- A vault that is the root of a Git worktree gets six commands in the palette
  (copy status, copy diff, commit all changes, pull, push, commit-and-sync)
  with timeouts, merge/rebase guards, and an automatic sync on an interval
  from the vault's own Git config (`silica.autoSyncMinutes`).

> **Backup warning.** Keep a backup of any vault you open. Reading is well
> covered; editing is newer code against files you cannot get back. The
> standing round-trip gate — `cargo test -p silica-text --test
> writer_roundtrip`, documented in [docs/silica/Writer gate.md](docs/silica/Writer%20gate.md)
> — proves the writer byte-identical over the 1,009-note corpus, the demo
> vault, a fixture vault of hostile byte shapes and every config file, canvas
> and base; add `SILICA_ROUNDTRIP_VAULT=/path/to/vault` to walk your own. The
> week of mixed use in both apps is the part only time supplies.

## Android companion

The Android client lives in its own repository:
**[lw-xiong/silica-android](https://github.com/lw-xiong/silica-android)**. This
repo ships the hub it pairs with — `crates/silica-lan-sync/src/lib.rs` is the
protocol source of truth — and the Android repo ships the APK.

<p align="center">
  <img src="docs/img/android/01-empty.png" alt="Android empty workspace" width="170">
  <img src="docs/img/android/02-reading.png" alt="Android reading view" width="170">
  <img src="docs/img/android/04-canvas.png" alt="Android canvas" width="170">
  <img src="docs/img/android/12-schemes.png" alt="Android color schemes" width="170">
</p>

- **Obsidian-shaped native client**: tab strip, floating pill navbar, drawer
  with file tree, quick switcher, command palette, tab switcher, full-text
  search, live-preview editor, reading view with Linked mentions, graph.
- **Rich blocks**: GFM tables, callouts (`> [!note]` …), `==highlight==`,
  `#tags`, `![[embeds]]`, `$$…$$` math blocks (styled source), frontmatter.
- **Canvas and PDF**: `.canvas` in a pannable/zoomable card renderer, `.pdf`
  through Android's `PdfRenderer`; attachments listed in the drawer and synced
  like any other vault file.
- **Five color schemes** mirroring this app's `obsidian` dark and `moonstone`
  light bases plus accent variants (Silica red, Obsidian violet, Moonstone
  light, Magma, Pacific).
- **LAN Direct sync + sync on save**: pair with the desktop hub using the
  6-digit code; save an edited note and it pushes automatically. No account,
  no subscription, no cloud, no Syncthing relay.
- Kotlin, framework views, zero runtime dependencies, MIT.
Measured on the test phone (POCO 21121210G, Android 14, HyperOS) against the
Obsidian Android build installed on the same phone (md.obsidian 1.15.1):

| | Silica for Android | Obsidian Android |
|---|---|---|
| APK size | **0.9 MB** release (938 KB; 1.2 MB debug = installed) | 17.0 MB (base + splits) |
| Cold start (launch → first frame) | **~0.43 s** (426–442 ms, 3 runs, debug build) | ~0.93–1.06 s |
| Memory (PSS, note open) | **~82 MB** total — ~10 MB Java heap, ~7 MB native heap; 44 MB is the graphics surface for a 1080×2400 screen | ~88 MB |
| Runtime dependencies | **0** — no WebView, no JS engine | Capacitor WebView (3.4 MB JS + 595 KB CSS) |
| Canvas, PDF, graph, live preview | native Kotlin views | WebView |

Obsidian's APK is 4.7 MB of WebView code wrapped around the 13 MB desktop web
app; this client is 0.9 MB of native Kotlin.

Android screenshots, architecture and protocol docs: [docs/DEMOS.md](https://github.com/lw-xiong/silica-android/blob/main/docs/DEMOS.md),
[docs/ARCHITECTURE.md](https://github.com/lw-xiong/silica-android/blob/main/docs/ARCHITECTURE.md),
[docs/PROTOCOL.md](https://github.com/lw-xiong/silica-android/blob/main/docs/PROTOCOL.md).

## LAN Direct sync

Silica can serve its vault to the Android app over the local network with no
cloud account:

```sh
# alongside the app: starts the hub on the vault while Silica runs
silica <vault> --lan-sync

# headless companion (also used by the Android tests)
cargo run -p silica-lan-sync -- <vault> --port 8787
```

The hub prints the LAN address, port and a six-digit pairing code (also written
to `.obsidian/lan-sync.json`). In the app: drawer → **Sync & hub**, enter
address, port and code, **Connect**, then **Sync now**.

- Transport: plain HTTP on the LAN with the pairing code in `X-Silica-Token` —
  trusted LANs only until TLS lands.
- Protocol v1: `GET /v1/ping`, `GET /v1/manifest`, `GET|PUT|DELETE /v1/file`,
  with token auth on every request (full contract in
  `crates/silica-lan-sync/src/lib.rs`).
- Three-way sync against a persisted base: deletions propagate only when the
  other side is unchanged; concurrent edits become
  `name.sync-conflict-<timestamp>-phone.md` copies; transfers are sha256
  verified and written atomically.
- Excluded from sync: `.obsidian/workspace.json`, `.trash/`, version
  snapshots, conflict copies; everything else — including `.pdf` and
  `.canvas` attachments — moves.

Version history is Silica's own store (snapshots on every save under
`.obsidian/.silica-versions/`), deliberately separate from Obsidian Sync; a
vault written only by Obsidian has no Silica history until Silica saves it
once, and Silica never touches Obsidian Sync's format.

## Benchmarks

Lenovo Legion 5 (CachyOS, AMD Ryzen 5 4600H, 12 threads), `silica-bench` on a
synthetic vault of 20,000 notes, 2,000 attachments, 35.3 MB of Markdown:

| Metric | Measured | Target / Gate |
| --- | --- | --- |
| Vault index (scan + read + index + resolve) | **395 ms** cold, **265 ms** warm | < 2.00 s (**PASS**) |
| Search (term index + parallel match) | **~1 ms** few hits; **~200 ms** for 18,462 hits | No perceptible delay |
| Markdown parse (20k notes) | **95 ms** (~5 µs/note) | No perceptible delay |
| HTML export (20k notes) | **2.29 s** (~8,746 notes/s) | Static site export |
| Peak RSS (full 20k-note index) | **~198 MB** | Lightweight |

Android companion comparison (0.9 MB APK, ~0.43 s cold start, ~82 MB PSS vs
Obsidian's 17 MB / ~1 s / ~88 MB): see [Android companion](#android-companion).

```sh
cargo run --release -p silica-bench -- generate /tmp/test-vault --notes 20000
cargo run --release -p silica-bench -- all /tmp/test-vault
# subcommands: index | search <term> | parse | export <out>
```

Every push to `main` and every pull request also runs the micro-benchmarks in
`crates/silica-bench/benches` (Markdown parse, HTML render, metadata index, link
resolution, search, quick-switcher fuzzy match, editor typing and undo) on
[CodSpeed](https://app.codspeed.io/lw-xiong/Silica), in CPU simulation, which
counts instructions instead of timing them, so results do not depend on the CI
machine. A pull request gets a report of what got faster or slower. Run them
locally with `just bench`, or `just bench-codspeed` for the CodSpeed numbers.

## Crates

| Crate | Responsibility |
| --- | --- |
| `silica` | GPUI application: window, workspace shell, Live Preview, reading view |
| `silica-vault` | Folder scanning, file kinds, `.obsidian` config reads |
| `silica-markdown` | Obsidian Flavored Markdown into one spanned tree, HTML renderer |
| `silica-cache` | Metadata cache and link resolution |
| `silica-search` | Query grammar, term-index pre-filter, parallel matcher |
| `silica-text` | Editor text model: buffer, selections, undo, edit plans |
| `silica-spell` | Hunspell dictionaries, custom word list, misspelling checks |
| `silica-suggest` | Autocompletion triggers, candidates, accepted-link writes |
| `silica-templates` | Template placeholders and date formats |
| `silica-formats` | On-disk formats: file kinds, `app.json`, JSON Canvas, Bases YAML |
| `silica-bases` | Bases expression language |
| `silica-commands` | 322 command ids and default hotkeys |
| `silica-canvas` | Canvas model: viewport, edges, selection, undo |
| `silica-pdf` | PDF rendering (pages, outline, find bar) and full-text indexing |
| `silica-math` | KaTeX-compatible pure-Rust TeX typesetting |
| `silica-highlight` | Prism.js tokenizer for fenced code; theme token painting |
| `silica-plugins` | QuickJS runtime host, shimmed Obsidian API, plugin discovery |
| `silica-net` | HTTP client abstraction, remote attachment / media fetcher |
| `silica-flashcards` | SM-2 flashcard store |
| `silica-ai` | Local OpenAI-compatible chat endpoint client |
| `silica-control` | Control socket protocol (`--control`) for IPC automation |
| `silica-mcp` | Model Context Protocol server driving Silica via control socket |
| `silica-llm-mcp` | Local LLM MCP server: digest, generate, models |
| `silica-lan-sync` | LAN Direct hub: vault file server + pairing for the Android app |
| `silica-git` | Vault Git operations: status, diff, commit, pull, push, sync, auto-sync interval |
| `silica-bench` | Benchmark suite and synthetic vault generator |

## Running it

```sh
cargo run --release -p silica -- "/path/to/vault"
cargo run --release -p silica -- docs/silica-demo   # bundled demo vault
cargo run --release -p silica -- "/path/to/vault" --control /run/user/1000/silica.sock
cargo run --release -p silica -- "/path/to/vault" --lan-sync
cargo test --workspace
```

`--control` exposes the app on a Unix socket speaking newline-delimited JSON.
Register the MCP server as
`{"mcpServers": {"silica": {"command": "target/release/silica-mcp"}}}`.
`silica-llm-mcp` reads `SILICA_LLM_URL` (default `http://127.0.0.1:11434/v1`);
`SILICA_LLM_DIGEST_ROOT` bounds the files `llm_digest` may read (default: a
`digest` folder beside the server's working directory; no unrestricted mode).

## Documentation

| Doc | Contents |
| --- | --- |
| [docs/silica/Specification.md](docs/silica/Specification.md) | Behaviour and formats: where Silica and Obsidian agree or diverge |
| [docs/silica/Development.md](docs/silica/Development.md) | Build, test and contribution workflow |
| [docs/silica/Plugins.md](docs/silica/Plugins.md) | Plugin classification, QuickJS host and API shim |
| [docs/silica/GPUI Kit.md](docs/silica/GPUI%20Kit.md) | Shared GPUI widgets and conventions |
| [docs/silica/Interaction probes.md](docs/silica/Interaction%20probes.md) | How Obsidian behaviour was measured and recorded |
| [docs/silica/UI parity backlog.md](docs/silica/UI%20parity%20backlog.md) | Known UI-parity gaps |
| [docs/silica-demo](docs/silica-demo) | Demo vault used by the README media |
| [docs/img/app](docs/img/app) | Screenshots and recordings |
| [silica-android docs](https://github.com/lw-xiong/silica-android/tree/main/docs) | Android client: demos, architecture, protocol, design |
| [CLAUDE.md](CLAUDE.md) | Agent instructions, repo layout and conventions |

## Limitations

- Math uses a KaTeX-compatible engine, not MathJax: genuinely unsupported TeX
  still shows source in red.
- HTML is drawn where it can be drawn faithfully and left as source where it
  cannot (`<sup>`/`<sub>` render; unsupported tags stay source).
- Local video plays with sound and ±10 s seeking; remote media opens in the
  system player.
- Android companion scope: math is styled monospace source, mermaid and inline
  images are not rendered, canvas is read-only, PDF is view-only, and there is
  no plugin support. It is a lean client, not the desktop feature set.
- Obsidian Sync and Publish are Obsidian's products, not file formats. Any
  file-level sync (git, Syncthing, Dropbox) works because files are all Silica
  needs.

## Silica vs Obsidian

Silica is a native Rust alternative to Obsidian that opens the same vault files. The differences that matter:

| | Silica | Obsidian |
| --- | --- | --- |
| Source / license | MIT, open source | Proprietary, closed source |
| Desktop UI | Native Rust + GPUI | Electron |
| Vault format | Opens an Obsidian vault unchanged — same `.obsidian`, Markdown, `.canvas`, `.base` | Obsidian's own format |
| Community plugins | Compatible plugins run in a per-plugin QuickJS host | Full plugin ecosystem |
| Android | Native companion (`silica-android`) with LAN Direct sync | Obsidian mobile apps; Obsidian Sync is a paid add-on |
| Local AI / MCP | `silica-mcp` and `silica-llm-mcp` servers; local OpenAI-compatible chat | Via community plugins |
| Platforms | Linux, Windows, macOS | Linux, Windows, macOS |

Silica is independent and not affiliated with Obsidian.

## Deliberately different

- Frontmatter links rewrite in place: only the link text changes, never the
  whole block.
- The command palette lists only runnable commands; the Hotkeys tab lists all
  322 ids so bindings stay visible.
- Default font is Liberation Sans; `appearance.json` fonts override it.
- Copying a folder leaves links inside the copies pointing at their originals
  (the copy is a snapshot, not a second vault).
- Merges and version restores land in the buffer unsaved, so they are reviewed
  before overwriting anything.

## FAQ

**What is Silica?**
Silica is a free, open-source (MIT) native Rust alternative to Obsidian that opens an existing Obsidian vault unchanged — same folder, same `.obsidian` configuration, same Markdown, `.canvas` and `.base` files — with no import or conversion.

**Is Silica an Obsidian alternative?**
Yes. Silica is a free, MIT-licensed, native Rust alternative to Obsidian with direct vault compatibility — a clean-room desktop client that opens Obsidian-format vaults unchanged. It is independent and not affiliated with Obsidian.

**Is Silica actively maintained?**
Yes — Silica is actively maintained: frequent commits and tagged releases (latest v1.1.1, December 2026). See [Releases](https://github.com/lw-xiong/Silica/releases) for the full history.

**What kind of app is Silica?**
A native, local-first PKM (personal knowledge management) and note-taking app for Markdown vaults, written in Rust on GPUI — an Obsidian-compatible desktop knowledge base for Linux, Windows and macOS.

**Does Silica work with my existing Obsidian vault?**
Yes. Point Silica at the vault folder; the folder stays the only source of truth. Keep a backup — reading is well covered, editing is newer code.

**Does Silica support Obsidian plugins?**
Yes. Installed plugins in `.obsidian/plugins/` are classified native, compatible or refused, and compatible plugins run in a per-plugin QuickJS host.

**Does Silica sync to Android or other devices?**
Yes — the Silica Android companion syncs the vault over LAN Direct with no account, subscription or cloud. Any file-level sync (Git, Syncthing, Dropbox) works too, because files are all Silica needs.

**Which platforms does Silica run on?**
Linux, Windows and macOS.

**Is Silica free?**
Yes, MIT licensed.

## License

MIT. See [LICENSE](LICENSE).
