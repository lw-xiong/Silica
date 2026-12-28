### fix(video): keep the audio output stream alive while a video plays

- The video player's `rodio::OutputStream` was bound to `_stream` inside the match arm, so it dropped immediately after the sink was created and the soundtrack never played.
- The stream is now held beside the sink for the whole play loop and dropped after it.
