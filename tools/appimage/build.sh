#!/usr/bin/env bash
# Build a Linux AppImage of Silica: one portable executable holding the
# release binary, the desktop entry and the icon theme.
#
#   tools/appimage/build.sh                                  # from target/release
#   tools/appimage/build.sh --binary path/to/silica --out dist
#   APPIMAGETOOL=/path/to/appimagetool tools/appimage/build.sh
#
# Layout of the AppDir (the AppImage runtime runs AppRun):
#   AppRun                         starts usr/bin/silica
#   silica.desktop                 the desktop entry, Exec=silica %u
#   silica.png, .DirIcon           the 512 px icon at the root
#   usr/bin/                       silica plus the MCP servers and bench when built
#   usr/share/applications/        the desktop entry
#   usr/share/icons/hicolor/       every size the repository cuts
#
# Needs appimagetool: a path in $APPIMAGETOOL, one on PATH, or the script
# downloads the continuous release into $XDG_CACHE_HOME/silica-appimagetool.
# Works without FUSE by extracting the tool (APPIMAGE_EXTRACT_AND_RUN=1).
#
# The AppImage does not bundle glibc or the desktop libraries the binary
# links against (Wayland/X11, xkbcommon, OpenSSL, ALSA, Vulkan driver); the
# target desktop supplies those, as it does for the tar.gz archive.
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
repo=$(cd "$here/../.." && pwd)

binary="$repo/target/release/silica"
out="$PWD"

while [ $# -gt 0 ]; do
  case $1 in
    --binary) binary=${2:?--binary needs a path}; shift ;;
    --out) out=${2:?--out needs a directory}; shift ;;
    -h|--help) sed -n '2,21p' "${BASH_SOURCE[0]}" | cut -c3-; exit 0 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
  shift
done

[ -x "$binary" ] || { echo "no executable binary at $binary" >&2; exit 1; }
binary=$(cd "$(dirname "$binary")" && pwd)/$(basename "$binary")

version=${VERSION:-$(sed -n 's/^version *= *"\([^"]*\)".*/\1/p' "$repo/Cargo.toml" | head -n 1)}
[ -n "$version" ] || { echo "cannot read the version from $repo/Cargo.toml; set VERSION" >&2; exit 1; }

source_dir="$repo/crates/silica/resources/linux"
[ -d "$source_dir/icons/hicolor" ] || { echo "missing $source_dir/icons/hicolor" >&2; exit 1; }

appdir=$(mktemp -d "${TMPDIR:-/tmp}/silica-appdir.XXXXXX")
chmod 755 "$appdir"   # appimagetool refuses an AppDir other users cannot read
trap 'rm -rf "$appdir"' EXIT

mkdir -p "$appdir/usr/bin" "$appdir/usr/share/applications" "$appdir/usr/share/icons"

# The main binary and whichever siblings the release build left beside it.
install -m 755 "$binary" "$appdir/usr/bin/silica"
sibling_dir=$(dirname "$binary")
for extra in silica-mcp silica-llm-mcp silica-bench; do
  if [ -x "$sibling_dir/$extra" ]; then
    install -m 755 "$sibling_dir/$extra" "$appdir/usr/bin/$extra"
  fi
done

# Desktop entry: the repository's own, Exec=silica %u resolves through the
# AppRun wrapper's PATH.
install -m 644 "$source_dir/silica.desktop" "$appdir/silica.desktop"
install -m 644 "$source_dir/silica.desktop" "$appdir/usr/share/applications/silica.desktop"

# Icon theme, plus the root 512 px icon and .DirIcon appimagetool expects.
cp -r "$source_dir/icons/hicolor/." "$appdir/usr/share/icons/hicolor/"
cp "$source_dir/icons/hicolor/512x512/apps/silica.png" "$appdir/silica.png"
cp "$source_dir/icons/hicolor/512x512/apps/silica.png" "$appdir/.DirIcon"

cat > "$appdir/AppRun" <<'APPRUN'
#!/bin/sh
here=$(dirname "$(readlink -f "$0")")
exec "$here/usr/bin/silica" "$@"
APPRUN
chmod +x "$appdir/AppRun"

tool=${APPIMAGETOOL:-}
if [ -z "$tool" ]; then
  if command -v appimagetool >/dev/null 2>&1; then
    tool=$(command -v appimagetool)
  else
    cache=${XDG_CACHE_HOME:-$HOME/.cache}/silica-appimagetool
    tool="$cache/appimagetool-x86_64.AppImage"
    if [ ! -x "$tool" ]; then
      mkdir -p "$cache"
      curl -fsSL -o "$tool" \
        https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage
      chmod +x "$tool"
    fi
  fi
fi
[ -x "$tool" ] || { echo "appimagetool is not executable: $tool" >&2; exit 1; }

mkdir -p "$out"
out=$(cd "$out" && pwd)
output="$out/silica-${version}-x86_64.AppImage"

# APPIMAGE_EXTRACT_AND_RUN lets the AppImage-packaged appimagetool run on a
# machine without a mounted FUSE; --no-appstream skips the network check.
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tool" --no-appstream "$appdir" "$output"

echo "$output"
