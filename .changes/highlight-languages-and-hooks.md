### feat(highlight): port Prism's long tail and the tokenizer hooks from Scoria

- The highlighter covered 80 languages; the long tail of 101 more Prism grammars and the hooks for markup-templating/XQuery languages are ported here (181 language modules, engine keeping empty tokens, HTML entity titles).
- Ported from MIT-licensed Scoria (`crates/scoria-highlight`); the grammar registry gains `resolve`, and the eight shared grammars pick up Scoria's fixes.
