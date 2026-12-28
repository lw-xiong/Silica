### feat(a11y): accessibility tree descriptions for Silica's drawn controls

- New `a11y` module (ported from Scoria, rewritten for Silica): the `Accessible` trait gives id'd elements AccessKit roles, names and states — buttons, toggles, check boxes, switches, tabs, lists, trees, text fields, dialogs, sliders and combo boxes — plus `tree_report` for the control socket.
- Wired: tab strip tabs (`a11y_tab`, position and selection), sidebar toggles (`a11y_toggle_button` with `sidebar_toggle_name`), ribbon and vault-profile icon buttons (`a11y_button`, named by their command), tab close / new tab, and the presentation's close and previous/next arrows.
- Settings rows: toggles are `a11y_switch` (row title, description, on), dropdown buttons `a11y_button`, row buttons `a11y_row_button` with `settings-button-*` ids; those three answer a client click through `a11y_on_click` wherever they are in the scrolled view.
- Settings nav is a tab list (`a11y_tab_list`, each tab `a11y_tab` with its place among Options + plugin tabs); command palette rows are `a11y_list_item` items that answer client clicks through `a11y_on_click`.
