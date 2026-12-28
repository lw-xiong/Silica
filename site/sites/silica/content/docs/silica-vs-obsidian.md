---
title: Silica vs Obsidian
description: How Silica compares with Obsidian — native Rust/GPUI vs Electron, MIT open source vs proprietary, direct vault compatibility, plugins, Android companion and local AI.
---

# Silica vs Obsidian

Silica is a free, open-source (MIT) **native Rust alternative to Obsidian with direct
vault compatibility**: it opens an Obsidian vault exactly as it sits on disk — the same
folder, the same `.obsidian` configuration, the same Markdown, `.canvas` and `.base`
files — with no import or conversion. It is an independent implementation and is not
affiliated with Obsidian.

| | Silica | Obsidian |
| --- | --- | --- |
| Source / license | MIT, open source | Proprietary, closed source |
| Desktop UI | Native Rust + GPUI | Electron |
| Vault format | Opens an Obsidian vault unchanged — same `.obsidian`, Markdown, `.canvas`, `.base` | Obsidian's own format |
| Community plugins | Compatible plugins run in a per-plugin QuickJS host | Full plugin ecosystem |
| Android | Native companion (`silica-android`) with LAN Direct sync | Obsidian mobile apps; Obsidian Sync is a paid add-on |
| Local AI / MCP | `silica-mcp` and `silica-llm-mcp` servers; local OpenAI-compatible chat | Via community plugins |
| Platforms | Linux, Windows, macOS | Linux, Windows, macOS |

## When to choose Silica

- You want a fast, native desktop app for an existing Obsidian vault and a clean-room,
  MIT-licensed implementation.
- You want the same vault on Android over your local network with no account, no
  subscription and no cloud.
- You want the vault folder to stay the only source of truth.

## When to stay on Obsidian

- You rely on the full community plugin ecosystem.
- You use Obsidian Sync or Obsidian Publish.

## Related

- [What Silica is](/docs/what-silica-is/)
- [Coming from Obsidian](/docs/from-obsidian/)
- [What differs from Obsidian](/docs/reference/differences/)
