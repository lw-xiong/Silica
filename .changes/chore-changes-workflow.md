### chore: per-change fragments in `.changes/`

- Every change now lands with a `.changes/<slug>.md` fragment (the release-note entry for that change) instead of hand-editing a changelog; `scripts/changes-merge.sh <version>` folds them into `CHANGELOG.md` at release and `--notes` prints the markdown for a release body.
- The rule is in `CONTRIBUTING.md` and `CLAUDE.md`; format in `.changes/README.md`.
