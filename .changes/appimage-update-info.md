### feat(release): AppImage update metadata and .zsync

- The AppImage's desktop entry carries `X-AppImage-Homepage`, `X-AppImage-Name`, `X-AppImage-Version` (from the build's version at build time), `X-AppImage-Arch` and `X-AppImage-UpdateURL`, so AppImage managers such as AppManager identify the app and see new versions.
- `appimagetool -u` embeds `gh-releases-zsync|lw-xiong|Silica|latest|silica-*-x86_64.AppImage.zsync` in the `.upd_info` section and `zsyncmake` writes `silica-<version>-x86_64.AppImage.zsync` beside the AppImage; the release workflow installs `zsync` and attaches the `.zsync` asset.
