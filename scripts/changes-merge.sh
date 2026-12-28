#!/usr/bin/env bash
# Folds the change fragments in .changes/*.md into CHANGELOG.md for a version.
#
#   scripts/changes-merge.sh <version>           fold into CHANGELOG.md, empty .changes/
#   scripts/changes-merge.sh <version> --notes   print the markdown only (release body)
set -euo pipefail
cd "$(dirname "$0")/.."

version="${1:?usage: scripts/changes-merge.sh <version> [--notes]}"
version="${version#v}"
notes_only="${2:-}"

shopt -s nullglob
fragments=( .changes/*.md )
bodies=()
for f in "${fragments[@]}"; do
  [ "$(basename "$f")" = "README.md" ] && continue
  bodies+=( "$(cat "$f")" )
done

if [ "${#bodies[@]}" -eq 0 ]; then
  echo "no fragments in .changes/" >&2
  exit 1
fi

section="## [${version}] - $(date +%F)"$'\n\n'
body="$(printf '%s\n\n' "${bodies[@]}" | sed 's/[[:space:]]*$//')"
markdown="${section}${body}"$'\n'

if [ "$notes_only" = "--notes" ]; then
  printf '%s' "$markdown"
  exit 0
fi

if [ -f CHANGELOG.md ]; then
  tmp="$(mktemp)"
  # * The new section is prepended below the title line, before older releases.
  {
    head -n 1 CHANGELOG.md
    printf '\n'
    printf '%s' "$markdown"
    tail -n +2 CHANGELOG.md
  } > "$tmp"
  mv "$tmp" CHANGELOG.md
else
  printf '# Changelog\n\n%s' "$markdown" > CHANGELOG.md
fi

for f in "${fragments[@]}"; do
  [ "$(basename "$f")" = "README.md" ] && continue
  rm -f "$f"
done
echo "folded ${#bodies[@]} fragment(s) into CHANGELOG.md under $version"
