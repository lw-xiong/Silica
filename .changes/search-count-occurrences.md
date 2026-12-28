### fix(search): count every occurrence, not every match line

- A note's result count added one per match *line*, where Obsidian counts every occurrence in the text; the number beside the file name now also shows occurrences, and is empty for a note matched by name alone (it showed `0`).
- `FileResult::results()` sums `hits.len()` (occurrences) plus each name hit (`name_ranges.len()`), and `flair()` reads `hits.len()`.
