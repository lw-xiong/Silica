### feat(search): count and highlight `path:` hits

- A `path:` term matched the file but its ranges were dropped by the matcher: `MatchSet` gains `path`, mapped back from the folded path.
- The result total adds each path hit and the name hits a second time, the number beside the file name counts path hits, and `FileResult` keeps `path_ranges` for them.
