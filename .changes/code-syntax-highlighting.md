### feat: highlight fenced code in the reading view and the editor

- `silica-highlight` existed as a crate but nothing in the app depended on it — code blocks were drawn as plain text. The reading view now paints `RBlock::Code` through `code_text` with the `--code-*` theme colours, and Live Preview/Source paint fenced block lines from per-line `CodeRun`s computed in the same parse as the highlights.
- `fit_runs` moves every run end back onto a character boundary of the line text before shaping, closing a Windows panic when stale spans of another text ended inside a multibyte character.
