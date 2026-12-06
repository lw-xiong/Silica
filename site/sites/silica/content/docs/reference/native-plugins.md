---
title: Writing a native plugin
description: A native plugin in Rust — the Plugin trait, the PluginContext's vault doors, registration, and what the surface does not include — walked through with a worked example.
---

# Writing a native plugin

A native plugin is Rust code compiled into Silica. It runs in-process: no QuickJS, no
sandbox, no bridge. That is the trade — full speed and real types, in exchange for the
responsibility that comes with vault access — and it is why native plugins either ship
with Silica or are compiled by you, never downloaded from a registry.

A plugin folder under `.obsidian/plugins/` carrying a `silica.json` marker is classified
native tier; Settings › Community plugins shows it as **Runs natively**.

## The walkthrough

A plugin is a struct that implements `Plugin`. This one writes a line into the note you
are reading — the shape every native plugin has, with nothing left out:

```rust
use silica_plugins::native::{NativeCommand, Plugin, PluginContext};
use serde_json::Value;

pub struct Scratchpad;

impl Plugin for Scratchpad {
    fn id(&self) -> &'static str { "scratchpad" }
    fn name(&self) -> &'static str { "Scratchpad" }

    fn commands(&self) -> Vec<NativeCommand> {
        vec![NativeCommand {
            id: "scratchpad:append".into(),
            name: "Append to the scratchpad".into(),
        }]
    }

    fn run_command(
        &self,
        id: &str,
        _value: Option<&Value>,
        ctx: &PluginContext<'_>,
    ) -> Result<(), String> {
        match id {
            "scratchpad:append" => {
                let note = (ctx.current_note)()
                    .ok_or("no note is open")?;
                let line = format!("- touched {note}\n");
                (ctx.append_file)("Scratchpad.md", &line)
                    .map_err(|e| e.to_string())?;
                (ctx.notice)("appended to Scratchpad.md");
                Ok(())
            }
            other => Err(format!("'{other}' is not a command this plugin registered")),
        }
    }
}
```

Four things to read off it:

- **`id()` is the plugin's stable name**, `name()` is what Settings and the palette show.
- **`commands()` is the palette list.** Each command's id is an ordinary command id, so
  it appears in the palette, in the hotkeys table, and in the control socket's
  `command` method exactly like the app's own — the [automation
  page](/docs/reference/automation/#the-control-socket) drives it the same way.
- **`run_command` matches on the id and returns `Err` for anything else.** The default
  trait implementation returns that error string for you; overriding it is the plugin.
- **`ctx` is the whole world a command gets.** The closures are how the app hands a
  plugin the vault without handing it the vault type.

## What a running command can reach

| Door | What it does |
|---|---|
| `vault_root` | The vault's path on disk |
| `read_file` | Read a vault-relative file's contents |
| `write_file` | Overwrite a vault-relative file |
| `append_file` | Append text to one |
| `create_file` | Create one — fails if it exists |
| `create_folder` | Create a folder, parents included |
| `delete_file` | Delete a file, through the trash |
| `rename_file` | Rename a file or folder |
| `list_dir` | List a vault-relative directory |
| `file_exists` | Ask whether a path exists |
| `metadata_cache` | A note's metadata as JSON — links, headings, tags, blocks |
| `open_note` | Open a note in the editor by path |
| `current_note` | The open note's vault-relative path, if any |
| `notice` | Show a line to the user, the way `Notice` does |

A command that gathers something — backlinks, outgoing links, a word count — has nowhere
to put the answer but the notice line: `run_command` returns only success or failure.
`metadata_cache` is the door for the answer, because it is the index.

## Registering it

`register_native` pushes a plugin into the registry at startup, and `register_all`
registers the ones that ship with Silica:

```rust
pub fn register_all() {
    for plugin in every_plugin() {
        register_native(plugin);
    }
}
```

The bundled native plugins, from the same list: Daily notes, Backlinks, Outgoing links,
Templates, Random note, Word count, Note composer, Zk Prefixer, Web viewer, Publish,
Slides, File recovery, **Audio recorder**, Bookmarks, Footnotes, Tag pane, Workspaces,
Slash commands, Open with default app, and Vault doctor. The audio recorder is the
reference implementation to read — three commands, a microphone stream kept out of the
state the audio callback holds, and `.wav` files under `.obsidian/attachments/`.

## What the native surface does not include

A native plugin contributes **commands**. The ribbon icons, the status-bar items, the
views and the settings tabs a plugin can register are the compatibility host's surface —
and even there, a view registration is recorded rather than drawn, because the native
app has no DOM to put it in. A native plugin's settings surface is therefore the mistake
to avoid expecting: if you need one, the compatibility tier is where it lives.

## The other two tiers

Vault-only JavaScript plugins — the ones that touch `app` and the vault index and
nothing else — run in a per-plugin QuickJS host with a shimmed `app`; their commands reach
the palette and their settings tab reaches Settings. A plugin that needs a DOM, Node,
Electron or CodeMirror is refused with the reason, and Settings says which:
**Does not run here**, naming the dependency it could not satisfy. The tier boundaries
are on the [compatibility](/docs/reference/compatibility/) page.

## Next

- [Automation and plugins](/docs/reference/automation/): the control socket and MCP.
- [Settings](/docs/settings/): where plugins appear in the app.
