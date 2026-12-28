### fix(config): an empty config file reads as missing and takes a write

- A zero-byte or whitespace-only `.obsidian/*.json` (left by a crash or a tool) was parsed as JSON and failed: reads errored and writes refused as unparseable.
- `Vault::read_config` now returns `None` for an empty body (after the BOM), and `write_config` treats it as a fresh file — keeping a byte order mark if the empty file carried one.
