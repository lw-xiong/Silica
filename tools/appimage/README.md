# AppImage

A Linux AppImage packages the release binary with its desktop entry and icon
theme into one portable file: no installation, no root, any distribution whose
desktop libraries Silica already needs.

```
tools/appimage/build.sh                                   # from target/release
tools/appimage/build.sh --binary path/to/silica --out dist
just appimage                                             # builds into dist/
```

It writes `silica-<version>-x86_64.AppImage` (the version comes from
`Cargo.toml` or `VERSION=`), then run it:

```
chmod +x silica-1.0.1-x86_64.AppImage
./silica-1.0.1-x86_64.AppImage ~/notes
```

## What is inside

The AppDir holds `AppRun` (executes `usr/bin/silica`), `silica.desktop` (the
repository entry, `Exec=silica %u`), `silica.png` / `.DirIcon` cut from the same
512 px icon, `usr/bin/silica` plus `silica-mcp`, `silica-llm-mcp` and
`silica-bench` when the build produced them, and the hicolor theme under
`usr/share/icons`. The desktop entry's `StartupWMClass=silica` is still the
Wayland `app_id` the window sets, so the task bar picks up the icon.

`tools/appimage/build.sh` needs `appimagetool`: set `APPIMAGETOOL`, have it on
`PATH`, or let the script fetch the continuous release into
`$XDG_CACHE_HOME/silica-appimagetool`. It extracts the tool when FUSE is not
available (`APPIMAGE_EXTRACT_AND_RUN=1`). The release workflow runs the script
on the Linux job and attaches the AppImage and its `.sha256` beside the
`.tar.gz`.

## Requirements on the target machine

Like the `.tar.gz` archive, the AppImage relies on the desktop's glibc and
graphics/audio libraries: a Vulkan-capable driver, Wayland or X11,
libxcb/libxkbcommon, OpenSSL and ALSA (all listed in the manual's
[Install and run](https://silica.cc/docs/install/)). It does not bundle those
or a private glibc.
