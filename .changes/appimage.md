### feat(release): ship a Linux AppImage

- `tools/appimage/build.sh` wraps the release binary, the desktop entry and the icon theme into one portable `silica-<version>-x86_64.AppImage`: `AppRun` execs `usr/bin/silica`, the root holds `silica.desktop`, `silica.png`/`.DirIcon`, `usr/share/icons/hicolor` carries every cut icon, and `silica-mcp`, `silica-llm-mcp` and `silica-bench` ride along when the build produced them.
- The script uses `appimagetool` from `$APPIMAGETOOL`, `PATH`, or downloads the continuous release into `$XDG_CACHE_HOME/silica-appimagetool`, extracting it when FUSE is absent; `just appimage` builds into `dist/`.
- The release workflow runs the script on the Linux job and attaches the AppImage and its `.sha256` beside the `.tar.gz`; the manual (`docs/install`) and download page mention it. The AppImage does not bundle glibc or the desktop libraries (Wayland/X11, xkbcommon, OpenSSL, ALSA, Vulkan driver) the binary links against.
