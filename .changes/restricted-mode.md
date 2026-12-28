### feat(plugins): Restricted mode — community plugins wait for a yes on this machine

- Whether a vault's community plugins may run is kept outside the vault in `restricted-mode.json` under Silica's config folder (canonical vault path → allowed). No answer means restricted: on by default.
- `silica-plugins::live::ensure` takes `restricted`; when on it keys as its own set, drops loaded compatibility hosts and loads none, so plugin commands, post-processors and code-block processors stop running. `VaultState` holds the flag (`restricted()`, `set_restricted()`).
- Settings → Community plugins gains a **Restricted mode** row with **Exit Restricted mode** / **Turn on Restricted mode**; the workspace records the answer, reloads hosts and reports it.
