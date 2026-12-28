### fix(audio): an audio embed plays its own file, not the one loaded before

- One global player served every `![[x.mp3]]` embed: clicking a second embed toggled the first file instead of loading the new one, and every embed showed the playing state of whichever file was loaded.
- The player now remembers its file: clicking the loaded file toggles play/pause, clicking another loads that file; the play glyph shows only on the embed whose file is playing.
