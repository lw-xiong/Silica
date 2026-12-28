### feat(theme): read the `--code-*` token colours

- `Theme` carried only `code_bg`; the eleven `--code-*` colours a highlighted code block paints tokens with are now resolved from the default cascade (`code_defaults`) and overridable by a CSS theme's own declarations.
