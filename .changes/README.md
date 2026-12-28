# Change fragments

Each change lands with one file here instead of editing a changelog by hand.
The file is the release-note entry for that change, folded in when the next
tag is cut.

Name it `<slug>.md` — lowercase, hyphenated, describing the change
(e.g. `canvas-handle-beats-connector.md`). Silica merges straight to `main`,
so there is no PR number in the name.

Write the entry as it should appear in the release notes: a `###` heading in
conventional-commit style, then bullets saying what changed and why. Nothing
else is needed.

At release time, `scripts/changes-merge.sh <version>` folds every fragment
into `CHANGELOG.md` under `## [<version>] - <date>` and empties this folder
(keeping this README). `scripts/changes-merge.sh <version> --notes` prints
the same markdown to stdout for a release body.
