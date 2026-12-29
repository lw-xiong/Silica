### ci: continuous benchmarks on CodSpeed

- `silica-bench` gains divan micro-benchmarks for the hot paths: Markdown parse,
  HTML render, the metadata index, link resolution, search (query parse, term
  index, matcher), the quick switcher's fuzzy match, and typing and undo in the
  editor's text model. They run on a synthetic vault built in memory by the same
  generator `silica-bench generate` writes to disk, now a library module.
- A new `codspeed` workflow runs them in CodSpeed's CPU simulation on every push
  to `main` and every pull request, so a pull request reports which of them got
  faster or slower. `just bench` and `just bench-codspeed` run them locally.
