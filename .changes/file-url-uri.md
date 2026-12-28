### fix: open media with a real file:// URI on every platform

- The system-player fallback and "open with default app" built `file://{path}` by hand: unescaped spaces and `#`, and on Windows backslashes and no leading slash (`file://C:\...`), so the OS could not open the file.
- A shared `workspace::file_url` builds `file:///C:/...` / `file:///home/...` with percent-encoding for every caller (video card, video fallback, canvas cards, open-with-default-app).
