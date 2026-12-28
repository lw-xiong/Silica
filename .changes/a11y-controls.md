### feat(a11y): accessibility tree descriptions for Silica's drawn controls

- New `a11y` module (ported from Scoria, rewritten for Silica): the `Accessible` trait gives id'd elements AccessKit roles, names and states — buttons, toggles, check boxes, switches, tabs, lists, trees, text fields, dialogs, sliders and combo boxes — plus `tree_report` for the control socket.
- First surfaces wired: the tab strip's tabs (`a11y_tab` with position and selection) and the sidebar toggles (`a11y_toggle_button` with the Obsidian name from `sidebar_toggle_name`).
