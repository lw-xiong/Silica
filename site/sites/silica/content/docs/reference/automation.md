---
title: Automation and plugins
description: Driving Silica from outside — the control socket's twenty-five methods, the MCP server an AI client speaks, and native plugins — for tests, scripts and integrations.
---

# Automation and plugins

Silica is drivable from the outside, on purpose. The same surface serves the test suite,
the tooling that records the README's screenshots, and anything you want to script against
your vault.

## The control socket

Start the app with `--control /tmp/silica-ctl.sock` and it binds a Unix socket there. The
protocol is newline-delimited JSON: write one request per line, read one reply per line,
and the reply carries the id you sent.

```json
{"id": 1, "method": "ping"}
{"id": 2, "method": "state"}
{"id": 3, "method": "command", "params": {"id": "editor:save-file"}}
```

| Method | Params | What it does |
|---|---|---|
| `ping` | — | Liveness; reports the protocol and app version |
| `protocol` | — | The machine-readable method table, each param's name, type and help text |
| `wait_loaded` | `timeout_ms` (int, default 10000) | Block until the vault has finished scanning and indexing, or answer `timed_out` |
| `wait_idle` | `frames` (int, default 2) | Block until that many consecutive frames have no pending work |
| `state` | `text` (bool, default false) | The whole shell as JSON — panes, focus, tabs, and the open note's text when asked |
| `open` | `name` (string, required) | Open a link target: `Note`, `Note#Heading` or `Note#^block-id` |
| `open_path` | `path` (string, required), `mode` (`reading`/`live`/`source`/`graph`) | Open a vault-relative path, in a chosen view |
| `set_mode` | `mode` (string, required) | Switch the open view |
| `command` | `id` (string, required) | Run a command by its Obsidian id |
| `keys` | `keys` (string[], required), `window` | Send GPUI keystrokes; `window` targets the main window, `capture` or `dashboard` |
| `type` | `text` (string, required), `window` | Insert text at the cursor |
| `click` | `x`, `y` (number, required), `button`, `count`, `mods` (string[]), `window` | Pointer click in window-local logical pixels; `count: 2` is a double click |
| `mouse` | `x`, `y` (number, required), `button`, `mods` | Move or hold a button at a position |
| `scroll` | `x`, `y`, `dx`, `dy` (number, required), `unit` (`lines`/`pixels`) | Wheel or trackpad scroll |
| `set_selection` | `start` (int, required), `end` | Select by byte offset into the note's UTF-8; `end` defaults to `start` |
| `scroll_to` | `line` (int, required) | Scroll the editor so a zero-based line is in view |
| `focus` | `set` (`workspace`/`editor`/`reading`/`graph`/`canvas`/`explorer`) | Report what is focused, or move focus; omit `set` to only report |
| `window` | `activate` (bool), `width`, `height` | Raise the window for a screenshot, or resize it |
| `graph_png` | — | The graph as an image |
| `read_file` / `write_file` | `path` (string, required) | Vault access, relative-path scoped; anything outside the vault is refused |
| `list_files` | `folder` | List a folder recursively; omit for the whole vault |
| `list_commands` | — | Every command the registry knows |
| `notice_clear` / `quit` | — | Clear the notice line, or exit |

`protocol` returns this table as JSON — each method with its params, types and help text —
so a client written against one version can read the next instead of hard-coding it.

Two rules make it safe to script against: a request the app does not know fails with an
error rather than doing nothing, and `state`'s keys are always present — `null` when there
is nothing to say — so a caller can index into it without guessing. The e2e tests and
`tools/readme-recording` both speak this protocol; the recordings of the app in this manual
were made through it, headless.

## The MCP server

`silica-mcp` speaks the Model Context Protocol over stdio, so an MCP-capable AI client can
drive the same app:

| Tool | What it does |
|---|---|
| `silica_launch` | Start the app on a vault |
| `silica_list_commands` | List the commands it can run |
| `silica_screenshot` | Capture the window |
| `silica_quit` | Shut it down |

That is the whole surface: launch, look, list, quit. Anything an agent needs beyond that
goes through the control socket the tool drives.

## Native plugins

A plugin folder under `.obsidian/plugins/` that carries a `silica.json` marker is **native
tier**: Rust code compiled into the application, running in-process with no QuickJS, no
sandbox and no bridge. Native plugins register themselves with `register_native` — or land
in `register_all` if they ship with Silica — implement the `Plugin` trait, and describe
themselves with an `id()`, a `name()`, a `commands()` list, and a `run_command()` per id:

```rust
impl Plugin for AudioRecorder {
    fn id(&self) -> &'static str { "audio-recorder" }
    fn name(&self) -> &'static str { "Audio recorder" }
    fn commands(&self) -> Vec<NativeCommand> { /* the palette rows */ }
    fn run_command(&self, id: &str, ctx: &PluginContext) -> Result<(), String> { /* … */ }
}
```

A running command receives a `PluginContext`: the vault root, closures to read, write and
append vault-relative files, list a folder, learn the open note, and a notice sink for a
line of text the user should see. Commands reach the palette and the control socket
exactly like the app's own — and Settings › Community plugins lists them, with the plugin
labelled **Runs natively**.
The bundled audio-recorder — the voice-note commands — is the reference implementation.

Vault-only **compatibility** plugins, written in JavaScript against Obsidian's API, run in
a per-plugin QuickJS host with a shimmed `app`; DOM-dependent ones are refused with the
reason. The tiers are on the [compatibility](/docs/reference/compatibility/) page.

## Next

- [Writing a native plugin](/docs/reference/native-plugins/): the worked walkthrough.
- [Settings](/docs/settings/): where plugins appear in the app.
- [Commands and hotkeys](/docs/reference/commands/): the ids a `command` call names.
