### feat(workspace): a new note opens with its title field focused instead of the rename prompt

- `file-explorer:new-file` used to open the "Rename file" prompt on the fresh `Untitled.md`. A new note now opens the view-header title in place, its stem selected and the keyboard in it (`Workspace::enter_view_title`), and falls back to the rename prompt only when the header is hidden (`showViewHeader` off) or the note failed to open.
- Typing a name and pressing Enter commits through the same path the header click uses (`commit_title` → `rename_with_links`).
