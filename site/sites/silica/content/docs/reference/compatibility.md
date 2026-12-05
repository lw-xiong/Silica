---
title: Obsidian compatibility
description: Silica's four compatibility tiers, what each one promises, the conformance numbers behind tier 1, and where the project currently stands against each.
---

# Obsidian compatibility

Compatibility with Obsidian is Silica's reason to exist, so it is worth being precise about
what is promised and what is merely intended. The project uses four tiers.

| Tier | Goal | Status |
|---|---|---|
| **1** | Vault and format compatibility: no conversion, no data loss | In scope, and first |
| **2** | Core feature parity with Obsidian's app and its 35 core plugins | In scope |
| **3** | Theme compatibility | A variable-level subset of the 1,047 CSS custom properties |
| **4** | Community plugin compatibility | DOM-dependent plugins are out of scope; vault-only plugins run, and a native plugin API exists |

## Tier 1: the vault and the formats

This is the tier that actually matters, because it is the one whose failure loses your work.
It means: Silica reads your vault without converting anything, and writes it without
damaging anything.

The evidence for it is two conformance suites, both **ratchets** in CI, meaning they are not
allowed to go down:

| Suite | Result |
|---|---|
| CommonMark 0.31.2 | **652 of 652** spec examples render byte-identical HTML |
| Obsidian 1.13.7 reading view | **1,008 of 1,009** corpus notes render the same canonical HTML |

The corpus is a real 1,009-note vault rendered by Obsidian itself, kept as expected output.
A third suite renames every note in it under every link format, moves its folders, and
renames its attachments, checking each time that every resolved link still resolves to the
same file, that no link appears or disappears, and that nothing outside the links changed.

### The one note that differs

Honesty about a ratchet means naming what it does not cover. One corpus note,
`edge/Probe Inlines`, does not match, on delimiter runs longer than two. Obsidian splits
them its own way: `~~~~` renders an empty strikethrough, `~~x~~~y~~` closes with two of
the three tildes, in `==== four ==x===y==` the mark opens on the run's second pair, and
`****a****` / `*****a*****` come out as `*a**` fragments rather than nested emphasis.

It is a degenerate case that no one writes on purpose. It is tracked rather than hidden,
and the suite is set at 1,008 so that a regression elsewhere cannot hide behind it.

### What tier 1 covers beyond Markdown

| | |
|---|---|
| File kinds and extensions | Notes, images, audio, video, PDF, Canvas, Base |
| Forbidden file-name characters | `* " \ / < > : \| ?`, and no leading dot |
| Frontmatter | Line 1 only, BOM and CRLF tolerated |
| Link resolution | Extensions, `/absolute`, `./relative`, ambiguous basenames in Obsidian's order |
| The metadata cache | Links, embeds, tags, headings, sections, list items with Obsidian's `parent` encoding, blocks, footnotes, frontmatter links with key paths |
| Config files | Sparse, optional, unknown keys round-trip |
| JSON Canvas 1.0 | Fields, z-order by array order, tab-indented output |
| Bases | Top-level keys and recursive filters |
| Command ids | All 256 of Obsidian 1.12.7's, with Obsidian's names and default hotkeys |

## Tier 2: feature parity

The app's own features and the 35 core plugins. This is the tier currently being built,
phase by phase:

| Phase | Gate | Status |
|---|---|---|
| 1. Spike | 50k-line editor, parser conformance corpus, 2 s vault index | **Done** |
| 2. Reader | A daily user browses their real vault with no missing content | **Done** |
| 3. Writer | The vault round-trips byte-identical after a week of mixed use in both apps | **Done**: the round-trip harness runs against a real vault in CI |
| 4. Parity | Core plugin parity | **Done**: canvas, Bases, the PDF viewer, math typesetting, the themes subset, `obsidian://` URIs and the CLI flags |
| 5. Ecosystem | Native plugin SDK | **Done**: native and vault-only compatibility plugins both run |

Note the shape of those gates: each is a claim about a person using the program, not a
checklist of features. The phase-2 gate was checked by opening every note of a real vault
and reading it, which is how two fidelity bugs, equal-width table columns and wrapping code
blocks, were found and fixed.

What is in and out today is [what differs from
Obsidian](/docs/reference/differences/).

## Tier 3: themes

Obsidian themes are CSS over 1,047 documented custom properties. Silica is not a browser, so
a theme's CSS cannot simply be applied. The plan is a **variable-level subset**: implement the
custom properties that carry the visual identity, meaning colors, fonts, sizes and radii,
and read a theme's values for them.

Today: `appearance.json`'s base theme, accent color and fonts are honored, and a `cssTheme`
is loaded and watched, so a theme change lands without a restart.

## Tier 4: community plugins

**DOM-dependent Obsidian plugins cannot run in Silica, and making them run is not a goal.**
They are JavaScript written against an Electron application's API, with Node and the DOM;
Silica is a native binary, and embedding a browser to host them would mean rebuilding the
thing whose absence is the point.

Everything else about the ecosystem has landed, though. Installed plugins are classified:
vault-only plugins — the ones that do not need a DOM — run in a per-plugin QuickJS host
with a shimmed `app`, and their commands reach the palette and their settings tab reaches
Settings. DOM-dependent plugins are refused with the reason rather than silently dropped.
A plugin carrying a `silica.json` marker is a **native plugin of Silica's own**, written
against the crate interface rather than the shim.

Your `community-plugins.json` and your plugins' manifests are read and shown in
[Settings](/docs/settings/), so the tab tells you truthfully what your vault has installed
and which of it runs.

## Next

- [What differs from Obsidian](/docs/reference/differences/): the current gap list.
- [How Silica works](/docs/reference/architecture/)
