//! What Silica's hand-drawn elements tell assistive technology.
//!
//! gpui hands a tree of AccessKit nodes to the platform (AT-SPI on Linux,
//! UI Automation on Windows, NSAccessibility on macOS) while a screen reader
//! or another client is listening, and builds nothing otherwise. An element
//! is in that tree when it has an element id and a role, and only then; a
//! `div` has neither until it is given them. [`Accessible`] is how a surface
//! gives them: one call per element, named for what the element is, so every
//! button in the app answers the same way and a change to how a button is
//! described is made here once.
//!
//! The names are Obsidian's: the string its element carries in `aria-label`,
//! which is also its tooltip (`docs/silica/Accessibility.md` records what was
//! read and how). The roles are not always Obsidian's. Its ribbon and pane
//! header buttons are `div`s with a label and no role, which Chromium exposes
//! as a named `generic`; gpui leaves a generic container out of the tree, and
//! a screen reader that is not told a thing is a button does not say so.
//! Silica says button.
//!
//! Nothing here makes an element reachable from the keyboard. The tree
//! describes; focus order and what Enter and Space do stay the element's own
//! business, and are held to what Obsidian does on the same element.

use accesskit::{ActionData, Live, Node, NodeId, TextPosition, TextSelection};
use gpui::{
    canvas, AccessibleAction, App, ClickEvent, ElementId, GlobalElementId, IntoElement,
    Orientation, Role, SharedString, StatefulInteractiveElement, Styled, Toggled, Window,
};
use serde_json::{json, Value};
use std::cell::{Cell, RefCell};
use std::hash::{Hash, Hasher};
use std::rc::Rc;

/// The role, name and state of an element, for the ones Silica draws itself.
///
/// Implemented for everything with an element id (`div().id(…)`), which is
/// what gpui needs to give a node an identity that lasts from frame to frame.
/// An element with an `on_click` is given the `click` action by gpui, and a
/// client's click arrives as a press and release at the element's centre, so
/// the element needs to be on screen and unobscured to take it.
pub trait Accessible: StatefulInteractiveElement + Sized {
    /// A button called `name`.
    fn a11y_button(self, name: impl Into<SharedString>) -> Self {
        self.role(Role::Button).aria_label(said(name))
    }

    /// A button called `name` that stays down: `pressed` says whether it is.
    /// AT-SPI reports it as a toggle button with or without `pressed`.
    fn a11y_toggle_button(self, name: impl Into<SharedString>, pressed: bool) -> Self {
        self.a11y_button(name).aria_toggled(toggled(pressed))
    }

    /// A button that cannot act now: Navigate back with nowhere to go back
    /// to, which Obsidian marks `aria-disabled`. It stays in the tree, as it
    /// stays on screen, and its node says it is unavailable. No AT-SPI
    /// client hears it: `accesskit_atspi_common` 0.19.1 gives every button
    /// `enabled sensitive` whatever the node says. gpui has no builder for
    /// it; it is set on the raw node, so an element takes this or
    /// [`a11y_dialog`](Accessible::a11y_dialog), not both.
    fn a11y_disabled(self, disabled: bool) -> Self {
        if disabled {
            self.a11y_synthetic_children(|builder| builder.parent_node().set_disabled())
        } else {
            self
        }
    }

    /// A check box called `name`, ticked or not: a confirmation's "Don't
    /// ask again", the one check box of Obsidian's that has a name (probe
    /// of 2026-12-25; a setting row's toggle is a check box without one).
    fn a11y_checkbox(self, name: impl Into<SharedString>, checked: bool) -> Self {
        self.role(Role::CheckBox)
            .aria_label(said(name))
            .aria_toggled(toggled(checked))
    }

    /// A setting row's button: named by its label ("Check for updates"),
    /// as Obsidian's `<button>` is by its text, and described by its row's
    /// title, which says of what. A row a plugin made of the button alone
    /// has the label for a title, and that is said once.
    fn a11y_row_button(self, label: impl Into<SharedString>, row: impl Into<SharedString>) -> Self {
        let (label, row) = (label.into(), row.into());
        let said_twice = row == label;
        let button = self.a11y_button(label);
        if said_twice {
            button
        } else {
            button.a11y_described(row)
        }
    }

    /// A click handler that answers a client's `click` itself, wherever the
    /// element is: gpui's own answer is a press at the node's centre, which
    /// a control scrolled out of its pane's sight never gets, and a section
    /// of Settings is longer than its window. The mouse's click and the
    /// client's run the same closure; the client's comes as a keyboard
    /// click, with no position and no modifiers.
    fn a11y_on_click(
        self,
        listener: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        let listener = Rc::new(listener);
        let asked = listener.clone();
        self.on_click(move |event, window, cx| listener(event, window, cx))
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                asked(&ClickEvent::default(), window, cx)
            })
    }

    /// What a control is for, beyond its name: a setting row's description
    /// under its title. Nothing is said for an empty one.
    fn a11y_described(self, description: impl Into<SharedString>) -> Self {
        let description = description.into();
        if description.is_empty() {
            self
        } else {
            self.aria_description(said(description))
        }
    }

    /// A setting row's toggle: a switch named by the row's title and
    /// described by the text under it, on or off. Obsidian's is an
    /// `<input type="checkbox">` inside a `label.checkbox-container` with
    /// no text: a `checkbox` with `checked` and **no name** (probe of
    /// 2026-12-25, `accessibility-settings.mjs`). The name here is the
    /// row's own title, which is the one string a person reads the toggle
    /// by; it is a departure, and a deliberate one. AT-SPI has no switch:
    /// it is told as a toggle button, `pressed` while it is on.
    fn a11y_switch(
        self,
        name: impl Into<SharedString>,
        description: impl Into<SharedString>,
        on: bool,
    ) -> Self {
        self.role(Role::Switch)
            .aria_label(said(name))
            .a11y_described(description)
            .aria_toggled(toggled(on))
    }

    /// A dropdown's closed face: a combo box named by its row's title,
    /// holding the option it shows, and `expanded` while its list is up.
    /// Obsidian's is a `<select>`: a `combobox` with its value, `expanded`
    /// and no name. The list, while it is up, is a
    /// [`a11y_list_box`](Accessible::a11y_list_box) of
    /// [`a11y_option`](Accessible::a11y_option)s drawn after the face.
    ///
    /// The value is also told as a child, the way Chromium tells a
    /// `<select>`'s (a `MenuListPopup` of `option`s under the combo box):
    /// one selected option named by the value. AT-SPI has no string value
    /// for a combo box and its adapter drops `expanded`, so on Linux the
    /// child is the only place the value is. `disabled` is a control that
    /// takes no click (a plugin's disabled row), set on the raw node
    /// here because the child already takes the element's one closure.
    fn a11y_combo_box(self, combo: ComboBox) -> Self {
        let ComboBox {
            name,
            description,
            value,
            expanded,
            disabled,
        } = combo;
        let shown = value.clone();
        self.role(Role::ComboBox)
            .aria_label(said(name))
            .a11y_described(description)
            .aria_value(said(value))
            .aria_expanded(expanded)
            .a11y_synthetic_children(move |builder| {
                if disabled {
                    builder.parent_node().set_disabled();
                }
                if shown.is_empty() {
                    return;
                }
                let mut option = Node::new(Role::MenuListOption);
                option.set_label(said(shown.clone()).to_string());
                option.set_selected(true);
                if let Some(bounds) = builder.parent_node().bounds() {
                    option.set_bounds(bounds);
                }
                let id = builder.synthetic_node_id("combo-value");
                builder.push_child(id, option);
            })
    }

    /// A slider: named by its row's title, with its number, its ends and
    /// its step, and the text drawn beside it ("16", "100%") as its value.
    /// Obsidian's is an `<input type="range">`: a `slider` with its
    /// numbers and no name.
    ///
    /// `on_set` is a client changing it: AT-SPI's `Value.SetCurrentValue`
    /// arrives as `SetValue` with a number, and `Increment` and `Decrement`
    /// are what UI Automation and VoiceOver ask for (AT-SPI has no way to
    /// ask for either). It is handed the value to set, already on the
    /// slider's grid and inside its ends, and only when that differs from
    /// the value now: see [`slider_request`].
    fn a11y_slider(
        self,
        name: impl Into<SharedString>,
        description: impl Into<SharedString>,
        slider: Slider,
        on_set: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        let on_set = Rc::new(on_set);
        let mut element = self
            .role(Role::Slider)
            .aria_label(said(name))
            .a11y_described(description)
            .aria_orientation(Orientation::Horizontal)
            .aria_numeric_value(slider.value)
            .aria_min_numeric_value(slider.min)
            .aria_max_numeric_value(slider.max)
            .aria_numeric_value_step(slider.step);
        if !slider.shown.is_empty() {
            element = element.aria_value(said(slider.shown.clone()));
        }
        for action in [
            AccessibleAction::SetValue,
            AccessibleAction::Increment,
            AccessibleAction::Decrement,
        ] {
            let (on_set, slider) = (on_set.clone(), slider.clone());
            element = element.on_a11y_action(action, move |data, window, cx| {
                if let Some(value) = slider_request(&slider, action, data) {
                    on_set(value, window, cx);
                }
            });
        }
        element
    }

    /// A text setting's closed face: Silica draws a field's value as plain
    /// text until a click opens the real input in its place, so the face
    /// is what stands for the field in the tree: a text input named by its
    /// row's title, holding the value, with the placeholder told as one.
    /// Its `click` opens the input, which then has the focus and the text
    /// interface. Obsidian's `<input type="text">` is a `textbox` named by
    /// its placeholder, or by nothing when it has none (a number field, a
    /// text area).
    fn a11y_field_face(
        self,
        name: impl Into<SharedString>,
        description: impl Into<SharedString>,
        value: impl Into<SharedString>,
        placeholder: impl Into<SharedString>,
    ) -> Self {
        let placeholder = placeholder.into();
        let element = self
            .role(Role::TextInput)
            .aria_label(said(name))
            .a11y_described(description)
            .aria_value(said(value));
        if placeholder.is_empty() {
            element
        } else {
            element.aria_placeholder(said(placeholder))
        }
    }

    /// A colour swatch that opens a picker: the Appearance tab's accent.
    /// Named by its row's title and holding the colour stored (a hex, or
    /// nothing at the default), as Obsidian's `<input type="color">` is a
    /// `ColorWell` with its value and no name. AT-SPI calls it a button.
    fn a11y_color_well(
        self,
        name: impl Into<SharedString>,
        description: impl Into<SharedString>,
        value: impl Into<SharedString>,
    ) -> Self {
        self.role(Role::ColorWell)
            .aria_label(said(name))
            .a11y_described(description)
            .aria_value(said(value))
    }

    /// A heading: a section's title inside a Settings tab, which a screen
    /// reader's heading keys stop at. Text has no node of its own.
    fn a11y_heading(self, name: impl Into<SharedString>, level: usize) -> Self {
        self.role(Role::Heading)
            .aria_label(said(name))
            .aria_level(level)
    }

    /// A list that is read, not picked from: the Hotkeys tab's commands,
    /// the pinned commands. `size` is how many rows it has, drawn or not.
    fn a11y_list(self, size: usize) -> Self {
        self.role(Role::List).aria_size_of_set(size)
    }

    /// A row of such a list, named by its text; `set` is its position
    /// counted from 1 and the list's size.
    fn a11y_list_item(self, name: impl Into<SharedString>, set: (usize, usize)) -> Self {
        self.role(Role::ListItem)
            .aria_label(said(name))
            .aria_position_in_set(set.0.saturating_sub(1))
            .aria_size_of_set(set.1)
    }

    /// A group of controls laid out along `orientation`. It has no name of
    /// its own: a name is what a person would be told on entering it, and
    /// Silica only uses the strings Obsidian shows.
    fn a11y_toolbar(self, orientation: Orientation) -> Self {
        self.role(Role::Toolbar).aria_orientation(orientation)
    }

    /// A tree: the element its rows are in. It has no name, as Obsidian's
    /// trees have none (they are not trees there at all: a pane's rows are
    /// unnamed `group`s or nothing, probe of 2026-12-24).
    ///
    /// For the keyboard's row to be told as the focus, the element that
    /// holds the keyboard has to be the tree or something around it, with a
    /// node: gpui reports a row that claims
    /// [`a11y_tree_row`](Accessible::a11y_tree_row)'s `keyboard` only while
    /// the focused node is above it.
    fn a11y_tree(self) -> Self {
        self.role(Role::Tree)
    }

    /// A pane that holds the keyboard for a tree inside it: Files and
    /// Bookmarks keep it on the whole pane, header included, so the pane is
    /// what has to have a node. Without a row of the keyboard's it is all a
    /// screen reader has to stand on.
    fn a11y_pane(self) -> Self {
        self.role(Role::Group)
    }

    /// What a tree's row is, apart from its name: how deep (`level` counts
    /// from 1), whether it is open (`None` for a row with nothing under
    /// it), and whether it is the pane's marked row (Obsidian's `is-active`:
    /// the open file in Files, the heading the caret is under in Outline),
    /// which is told as selected. A row that is not marked says nothing
    /// about selection, since the panes without a mark have no selection.
    fn a11y_tree_item(self, level: usize, expanded: Option<bool>, marked: bool) -> Self {
        let mut element = self.role(Role::TreeItem).aria_level(level);
        if let Some(expanded) = expanded {
            element = element.aria_expanded(expanded);
        }
        if marked {
            element = element.aria_selected(true);
        }
        element
    }

    /// A tree row's name, its place among the rows under the same parent
    /// (`set` is the position counted from 1 and the size, from
    /// [`set_positions`]) and whether it is the keyboard's row (Obsidian's
    /// `has-focus` ring) in a pane that has the keyboard. The name is the
    /// row's text, which is all Obsidian gives a row. The keyboard's row is
    /// the tree's active descendant: the pane keeps the focus, as it does
    /// in Obsidian, and the row is what a screen reader is told it is on.
    /// At most one row of a window may claim it in a frame.
    ///
    /// AccessKit counts a position from zero (its adapters add the one), so
    /// that is what it is handed. Its adapters take the size of a set from
    /// the row's container and not from the row, which a tree drawn as a
    /// flat list of rows cannot answer for more than one set; the row says
    /// its own set's size all the same, which is what the property means,
    /// and until an adapter reads it a client is told the position alone
    /// (`docs/silica/Accessibility.md`, "What reaches AT-SPI").
    fn a11y_tree_row(
        self,
        name: impl Into<SharedString>,
        set: (usize, usize),
        keyboard: bool,
    ) -> Self {
        let element = self
            .aria_label(said(name))
            .aria_position_in_set(set.0.saturating_sub(1))
            .aria_size_of_set(set.1);
        if keyboard {
            element.aria_active_descendant()
        } else {
            element
        }
    }

    /// A one-line text field: its name, what it holds, and where the caret
    /// and the selection are in it. See [`TextField`].
    ///
    /// The text is told twice, as the node's value and as text runs under
    /// it. The runs are what makes a platform's text interface (AT-SPI's
    /// `Text`, UI Automation's text pattern) answer for the field at all:
    /// AccessKit offers it only for a text input that has them, and a screen
    /// reader reads a character, a word or the selection through it. The
    /// runs are not elements, so they are synthetic children, and the
    /// selection, which gpui has no builder for, is set on the raw node from
    /// the same place.
    ///
    /// `on_select` is a client moving the caret or the selection (AT-SPI's
    /// `SetCaretOffset` and `SetSelection`, which a screen reader's review
    /// commands and a braille display's routing keys use): it is handed the
    /// new anchor and head as byte offsets into the text this frame told.
    fn a11y_text_field(
        self,
        field: TextField,
        on_select: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let TextField {
            search,
            name,
            text,
            anchor,
            head,
            list,
        } = field;
        // A NUL as a space, which is as long: the offsets still hold
        // (see [`said`]).
        let text = if text.contains('\0') {
            text.replace('\0', " ")
        } else {
            text
        };
        let mut element = self
            .role(if search {
                Role::SearchInput
            } else {
                Role::TextInput
            })
            .aria_value(text.clone());
        if !name.is_empty() {
            element = element
                .aria_label(said(name.clone()))
                .aria_placeholder(said(name));
        }
        // The runs' node ids exist only once the field's own node does, at
        // prepaint; the request for a selection names them, long after.
        let told: Rc<RefCell<Vec<(NodeId, TextRun)>>> = Rc::default();
        let asked = told.clone();
        element = element.on_a11y_action(
            AccessibleAction::SetTextSelection,
            move |data, window, cx| {
                let Some(ActionData::SetTextSelection(selection)) = data else {
                    return;
                };
                let offsets = {
                    let told = asked.borrow();
                    let offset = |position: &TextPosition| {
                        let run = told.iter().position(|(id, _)| *id == position.node)?;
                        let runs: Vec<&TextRun> = told.iter().map(|(_, run)| run).collect();
                        Some(text_offset(&runs, run, position.character_index))
                    };
                    offset(&selection.anchor).zip(offset(&selection.focus))
                };
                if let Some((anchor, head)) = offsets {
                    on_select(anchor, head, window, cx);
                }
            },
        );
        element.a11y_synthetic_children(move |builder| {
            let runs = text_runs(&text);
            // A run has no box of its own to measure; it is given the
            // field's, so a client asking where the text is gets the field.
            let bounds = builder.parent_node().bounds();
            let ids: Vec<NodeId> = (0..runs.len())
                .map(|ix| builder.synthetic_node_id(("text-run", ix)))
                .collect();
            let position = |offset: usize| {
                let (run, character_index) = text_position(&runs, offset);
                TextPosition {
                    node: ids[run],
                    character_index,
                }
            };
            let selection = TextSelection {
                anchor: position(anchor),
                focus: position(head),
            };
            for (id, run) in ids.iter().zip(&runs) {
                let mut node = Node::new(Role::TextRun);
                node.set_value(run.value.clone());
                node.set_character_lengths(run.character_lengths.clone());
                node.set_word_starts(run.word_starts.clone());
                if let Some(bounds) = bounds {
                    node.set_bounds(bounds);
                }
                builder.push_child(*id, node);
            }
            builder.parent_node().set_text_selection(selection);
            if let Some(list) = &list {
                list.write(builder.parent_node());
            }
            *told.borrow_mut() = ids.into_iter().zip(runs).collect();
        })
    }

    /// A list box: the element the rows of a list to pick from are in, the
    /// command palette's, the quick switcher's, a chooser's and the editor's
    /// suggestion popup. It has no name, as the lists have none in Obsidian
    /// (they are no lists there at all: a `div` of `div`s, the picked row
    /// marked by a class, probe of 2026-12-24). `size` is how many rows the
    /// list has, drawn or not: AccessKit's adapters read a row's set size
    /// from its container, and a flat list is one set, so here it arrives.
    fn a11y_list_box(self, size: usize) -> Self {
        self.role(Role::ListBox).aria_size_of_set(size)
    }

    /// A row of a list box: an option named by the row's text, its place
    /// among all the list's rows (`set` is the position counted from 1 and
    /// the size, since a list draws only the rows in view), and whether it
    /// is the row Enter takes (Obsidian's `is-selected`), which is told as
    /// selected; every other row says it is not, as an option does.
    ///
    /// That the keyboard is on the row is not said here. The keyboard is in
    /// a field beside the list, not above it, so gpui's active descendant
    /// does not apply; the field names the row instead, see [`ListFocus`].
    fn a11y_option(
        self,
        name: impl Into<SharedString>,
        set: (usize, usize),
        selected: bool,
    ) -> Self {
        self.role(Role::ListBoxOption)
            .aria_label(said(name))
            .aria_position_in_set(set.0.saturating_sub(1))
            .aria_size_of_set(set.1)
            .aria_selected(selected)
    }

    /// A tab list: the element a tab group's headers are in, the strip over
    /// a group of the main area and the row of icons over a sidebar. It has
    /// no name (Obsidian's container is ignored in its tree). `size` is how
    /// many tabs the group has; as with a list box, AccessKit's adapters
    /// read a tab's set size from here. They read it from here for
    /// everything else in the strip as well, so the "New tab" button and a
    /// tab's "Close" carry the number too, without a position to go with it.
    fn a11y_tab_list(self, size: usize) -> Self {
        self.role(Role::TabList).aria_size_of_set(size)
    }

    /// A tab's header: named by the tab's title, or by the pane's name for
    /// a sidebar's icon (the `aria-label` of Obsidian's
    /// `.workspace-tab-header`, which Chromium exposes as a `group` of that
    /// name, probe of 2026-12-24), its place among the group's tabs (`set`
    /// is the position counted from 1 and the size), and whether it is the
    /// group's active tab (Obsidian's `is-active`), which is told as
    /// selected; every other tab says it is not. Each group has its own
    /// selected tab, as each has its own tab list.
    fn a11y_tab(self, name: impl Into<SharedString>, set: (usize, usize), selected: bool) -> Self {
        self.role(Role::Tab)
            .aria_label(said(name))
            .aria_position_in_set(set.0.saturating_sub(1))
            .aria_size_of_set(set.1)
            .aria_selected(selected)
    }

    /// A modal: a dialog that takes the keyboard and the pointer from the
    /// window behind it, which stays in the tree as it stays on screen (and
    /// as Obsidian's stays in Chromium's). `name` is the modal's title, the
    /// text Obsidian draws in `.modal-title`; a modal without one (the
    /// command palette, the quick switcher, a chooser) has no name.
    /// `description` is what the modal asks or says under its title, if it
    /// says anything.
    ///
    /// The one modal of Obsidian's whose tree was read, the command
    /// palette, is no dialog: a `generic` around a text box, with nothing
    /// to say the rest of the window is out of reach (probe of 2026-12-24).
    /// That it is modal has no gpui builder, so it is set on the raw node.
    ///
    /// A dialog is told as the focus only if it is the element that tracks
    /// the focused handle. A modal whose keyboard is in a field of its own
    /// must not track that handle on the dialog as well: two nodes of one
    /// frame claiming the focus is a panic in a debug build.
    fn a11y_dialog(self, name: Option<SharedString>, description: Option<SharedString>) -> Self {
        let mut element = self.role(Role::Dialog);
        if let Some(name) = name {
            element = element.aria_label(said(name));
        }
        if let Some(description) = description.filter(|text| !text.is_empty()) {
            element = element.aria_description(said(description));
        }
        element.a11y_synthetic_children(|builder| builder.parent_node().set_modal())
    }

    /// The control of a dialog the keyboard is on, where the dialog itself
    /// holds the keyboard and moves a ring among its controls: told as the
    /// focus, the way a tree's keyboard row is. At most one element of a
    /// window may claim it in a frame, and only under the focused node.
    fn a11y_keyboard(self, here: bool) -> Self {
        if here {
            self.aria_active_descendant()
        } else {
            self
        }
    }

    /// A notice: the message that comes up in the window's corner and goes
    /// again by itself. Its text is its name, and it is a polite live
    /// region, so a screen reader says the text when the notice comes up
    /// (and again if the text changes) without the focus going anywhere:
    /// polite, because a notice reports what was done and interrupts
    /// nothing. The role is an alert, which AT-SPI calls a notification.
    /// gpui has no builder for a live region; it is set on the raw node.
    fn a11y_notice(self, text: impl Into<SharedString>) -> Self {
        self.role(Role::Alert)
            .aria_label(said(text))
            .a11y_synthetic_children(|builder| builder.parent_node().set_live(Live::Polite))
    }
}

/// What ties a text field to the list its Up and Down move through: the
/// combobox pattern, in which the field keeps the keyboard, says which list
/// it controls (AT-SPI's `controller-for`) and names the list's highlighted
/// row as its active descendant, which AccessKit's adapters report as the
/// focus. So a screen reader is told the row as the arrows move, though the
/// keyboard never leaves the field.
///
/// gpui has a builder for neither relation, and both take the node id of
/// another element, which gpui does not hand out. The id is the hash of the
/// element's id path, though, and `Window::with_global_id` builds the path
/// of any id under the element being drawn. So the surface draws
/// [`ListFocus::probe`] before the field, as a child of an element that is
/// around both the field and the list, and says by what ids the list and
/// the row are reached from there; the probe works the two node ids out in
/// prepaint, and the field, prepainted after it, writes them on its own
/// node ([`TextField::list`]). A row that is no node of the frame leaves
/// the focus on the field (AccessKit ignores an active descendant that is
/// not in the tree); a controlled list that is not in the tree it does not
/// forgive, so the surface names the list only in a frame it draws it in.
#[derive(Clone, Default)]
pub struct ListFocus(Rc<Cell<ListNodes>>);

/// The node of the list a field controls and of the list's highlighted row.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
struct ListNodes {
    list: Option<NodeId>,
    row: Option<NodeId>,
}

impl ListFocus {
    /// An element of no size that works out the node ids of the list and of
    /// its highlighted row. `list` is `None` in a frame that draws no list;
    /// otherwise the ids from the probe's parent down to the element with
    /// [`Accessible::a11y_list_box`] (or a tree), every element with an id
    /// on the way included, and then the ids from the list down to the
    /// highlighted row, if a row is highlighted.
    pub fn probe(
        &self,
        list: Option<(Vec<ElementId>, Option<Vec<ElementId>>)>,
    ) -> impl IntoElement {
        let nodes = self.0.clone();
        canvas(
            move |_, window, _| {
                let found = match &list {
                    // With nobody listening no tree is built, and the ids
                    // are not worth working out.
                    Some((list, row)) if window.is_a11y_active() => ListNodes {
                        list: node_id(window, list, &[]),
                        row: row.as_ref().and_then(|row| node_id(window, list, row)),
                    },
                    _ => ListNodes::default(),
                };
                nodes.set(found);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .size_0()
    }

    /// The two relations, on the field's node.
    fn write(&self, node: &mut Node) {
        let ListNodes { list, row } = self.0.get();
        if let Some(list) = list {
            node.set_controls(vec![list]);
        }
        if let Some(row) = row {
            node.set_active_descendant(row);
        }
    }
}

/// The node id gpui gives the element reached by the ids of `path` and then
/// of `rest` from the element being drawn. A node's id is the hash of its
/// element's id path, and a [`GlobalElementId`] hashes as that number.
fn node_id(window: &mut Window, path: &[ElementId], rest: &[ElementId]) -> Option<NodeId> {
    let (first, path, rest) = match (path.split_first(), rest.split_first()) {
        (Some((first, path)), _) => (first, path, rest),
        (None, Some((first, rest))) => (first, rest, &[][..]),
        (None, None) => return None,
    };
    if path.is_empty() && rest.is_empty() {
        return Some(window.with_global_id(first.clone(), |id, _| path_hash(id)));
    }
    window.with_id(first.clone(), |window| node_id(window, path, rest))
}

/// The number a [`GlobalElementId`] hashes as: it writes one `u64`, the
/// hash of its path, and nothing else.
fn path_hash(id: &GlobalElementId) -> NodeId {
    struct Written(u64);
    impl Hasher for Written {
        fn write(&mut self, _: &[u8]) {}
        fn write_u64(&mut self, n: u64) {
            self.0 = n;
        }
        fn finish(&self) -> u64 {
            self.0
        }
    }
    let mut written = Written(0);
    id.hash(&mut written);
    NodeId(written.finish())
}

/// Each row's position among its siblings and how many they are, from the
/// rows' depths in the order they are drawn: the rows under one parent are
/// the ones at the same depth with nothing shallower between them. A tree
/// drawn as a flat list has no other record of it, and a virtualized one
/// draws only some of its rows, so a client cannot count them itself.
pub fn set_positions(depths: impl IntoIterator<Item = usize>) -> Vec<(usize, usize)> {
    fn close(sets: Vec<Vec<usize>>, out: &mut [(usize, usize)]) {
        for set in sets {
            for ix in &set {
                out[*ix].1 = set.len();
            }
        }
    }
    let mut out: Vec<(usize, usize)> = Vec::new();
    // The set still being walked at each depth.
    let mut open: Vec<Vec<usize>> = Vec::new();
    for (ix, depth) in depths.into_iter().enumerate() {
        if open.len() > depth + 1 {
            close(open.split_off(depth + 1), &mut out);
        }
        // A row more than one level under the row before it (an h3 right
        // under an h1) opens the levels between them empty.
        open.resize_with(depth + 1, Vec::new);
        open[depth].push(ix);
        out.push((open[depth].len(), 0));
    }
    close(open, &mut out);
    out
}

/// `name`'s position, counted from 1, among the tabs of `tabs` that are
/// shown (each is its name and whether it is), and how many are shown:
/// what a sidebar's tab says of its place, since a pane whose plugin is off
/// has no tab. `None` when no tab has that name. A tab that is not shown
/// gets the position it would have, and nothing draws it.
pub fn shown_position(tabs: &[(&str, bool)], name: &str) -> Option<(usize, usize)> {
    let at = tabs.iter().position(|(tab, _)| *tab == name)?;
    let shown = |tabs: &[(&str, bool)]| tabs.iter().filter(|(_, on)| *on).count();
    Some((shown(&tabs[..at]) + 1, shown(tabs)))
}

/// The name of the view header's mode switch: Obsidian's `aria-label`, three
/// lines there ("Current view: editing", "Click to read", "Ctrl+Click to open
/// to the right") that reach Chromium's tree joined by spaces, which is the
/// form a name can have here. Live Preview and source mode are both
/// "editing" (probe of 2026-12-25).
pub fn mode_switch_name(reading: bool) -> &'static str {
    if reading {
        "Current view: reading Click to edit Ctrl+Click to open to the right"
    } else {
        "Current view: editing Click to read Ctrl+Click to open to the right"
    }
}

/// The name of a sidebar's collapse toggle. Obsidian 1.15.1 gives the two
/// none at all (`aria-label=""`; a hover says "Collapse" or "Expand" for
/// either); these are the labels 1.16.2 gave them when it made them buttons,
/// taken early because a button without a name tells a screen reader
/// nothing, and "Collapse" would not say which sidebar.
pub fn sidebar_toggle_name(left: bool) -> &'static str {
    if left {
        "Toggle left sidebar"
    } else {
        "Toggle right sidebar"
    }
}

/// A string as assistive technology is told it: without its NUL characters.
/// A name, a description or a value goes to a Linux screen reader as a
/// D-Bus string, which cannot hold one, and the accessibility bus drops the
/// whole application for sending it: one heading `# a\0b` in the Outline,
/// one installed plugin whose manifest names it so, and the window is gone
/// from the tree until Silica is started again. A NUL draws as nothing, so
/// what is told is still what is read on screen.
pub fn said(text: impl Into<SharedString>) -> SharedString {
    let text = text.into();
    if text.contains('\0') {
        text.replace('\0', "").into()
    } else {
        text
    }
}

/// What a dropdown's closed face tells assistive technology: see
/// [`Accessible::a11y_combo_box`].
pub struct ComboBox {
    /// The row's title.
    pub name: SharedString,
    /// The text under the title; empty for none.
    pub description: SharedString,
    /// The option shown.
    pub value: SharedString,
    /// Whether the option list is up.
    pub expanded: bool,
    /// A control that takes no click.
    pub disabled: bool,
}

/// A slider's numbers and the text drawn beside it: see
/// [`Accessible::a11y_slider`].
#[derive(Clone, Debug, PartialEq)]
pub struct Slider {
    pub value: f64,
    pub min: f64,
    pub max: f64,
    /// The distance between two values the slider can hold; not above zero
    /// for a slider without a grid.
    pub step: f64,
    /// What is drawn beside the track: "16", "100%". Empty for nothing.
    pub shown: SharedString,
}

/// The value a client's request sets a slider to, or `None` when the
/// request changes nothing or is not one a slider answers. `SetValue` with
/// a number goes to the nearest value on the slider's grid (the values a
/// click on its track can reach: the least plus a whole number of steps),
/// `Increment` and `Decrement` one step up or down; all three stop at the
/// ends, and the far end is always one of the values. A number that is not
/// one (`NaN`) is refused.
pub fn slider_request(
    slider: &Slider,
    action: AccessibleAction,
    data: Option<&ActionData>,
) -> Option<f64> {
    let (low, high) = (slider.min.min(slider.max), slider.min.max(slider.max));
    let step = if slider.step > 0. { slider.step } else { 1. };
    let asked = match (action, data) {
        (AccessibleAction::SetValue, Some(ActionData::NumericValue(value))) => *value,
        (AccessibleAction::Increment, _) => slider.value + step,
        (AccessibleAction::Decrement, _) => slider.value - step,
        _ => return None,
    };
    if asked.is_nan() {
        return None;
    }
    let asked = asked.clamp(low, high);
    // The far end is a value of its own even where the range is no whole
    // number of steps: a track's last cell is the most it holds.
    let value = if asked >= high {
        high
    } else {
        (low + ((asked - low) / step).round() * step).min(high)
    };
    ((value - slider.value).abs() > 1e-9).then_some(value)
}

/// What a text field tells assistive technology.
///
/// `name` is the field's placeholder, because that is the name Obsidian's
/// fields have: none of its inputs carries an `aria-label` or a `<label>`,
/// and Chromium names an unlabelled input by its placeholder ("Select a
/// command...", "Search...", probe of 2026-12-24). It is told as the
/// placeholder too, as Chromium tells it. A field without a placeholder has
/// no name, in Obsidian and here. `search` is an `<input type="search">`,
/// the panes' filters and the Search pane's field, which Chromium calls a
/// search box. `anchor` and `head` are byte offsets into `text`, the head
/// being where the caret is. `list` is the list the field's Up and Down
/// move through, if it has one: see [`ListFocus`].
pub struct TextField {
    pub search: bool,
    pub name: SharedString,
    pub text: String,
    pub anchor: usize,
    pub head: usize,
    pub list: Option<ListFocus>,
}

/// One AccessKit text run: a stretch of a field's text with the byte length
/// of each of its characters and the characters its words start at.
#[derive(Debug, PartialEq)]
struct TextRun {
    value: String,
    character_lengths: Vec<u8>,
    word_starts: Vec<u8>,
}

/// AccessKit indexes a run's characters with a byte, so a run holds at most
/// this many; a longer text is told as several runs in a row.
const RUN_CHARACTERS: usize = 255;

/// A field's text as text runs: always at least one, an empty one for an
/// empty field, since a field with no run has no text interface. A character
/// is a `char`, the unit the field's own Left and Right step by; a word
/// starts at the first character and at every character that follows
/// whitespace, so trailing spaces belong to the word before them, which is
/// AccessKit's convention and the stops the field's Ctrl+Right makes less
/// the spaces.
fn text_runs(text: &str) -> Vec<TextRun> {
    let chars: Vec<char> = text.chars().collect();
    let starts_word =
        |ix: usize| ix == 0 || (chars[ix - 1].is_whitespace() && !chars[ix].is_whitespace());
    let mut runs: Vec<TextRun> = chars
        .chunks(RUN_CHARACTERS)
        .enumerate()
        .map(|(chunk, run)| TextRun {
            value: run.iter().collect(),
            character_lengths: run.iter().map(|c| c.len_utf8() as u8).collect(),
            word_starts: (0..run.len())
                .filter(|ix| starts_word(chunk * RUN_CHARACTERS + ix))
                .map(|ix| ix as u8)
                .collect(),
        })
        .collect();
    if runs.is_empty() {
        runs.push(TextRun {
            value: String::new(),
            character_lengths: Vec::new(),
            word_starts: Vec::new(),
        });
    }
    runs
}

/// The byte offset in the whole text of a character of a run: the inverse of
/// [`text_position`], for a selection a client asks for. A character past
/// the run's end is the run's end.
fn text_offset(runs: &[&TextRun], run: usize, character: usize) -> usize {
    let before: usize = runs[..run].iter().map(|run| run.value.len()).sum();
    let within: usize = runs[run]
        .character_lengths
        .iter()
        .take(character)
        .map(|len| *len as usize)
        .sum();
    before + within
}

/// The run and the character in it that the byte `offset` of the whole text
/// falls on. The end of one run is told as the start of the next, and the
/// end of the text as one past the last run's last character.
fn text_position(runs: &[TextRun], offset: usize) -> (usize, usize) {
    let mut before = 0;
    for (ix, run) in runs.iter().enumerate() {
        let last = ix + 1 == runs.len();
        if offset < before + run.value.len() || last {
            let mut bytes = before;
            let character = run
                .character_lengths
                .iter()
                .take_while(|len| {
                    bytes += **len as usize;
                    bytes <= offset
                })
                .count();
            return (ix, character);
        }
        before += run.value.len();
    }
    (0, 0)
}

impl<E: StatefulInteractiveElement> Accessible for E {}

/// AccessKit's three-valued toggle from a button that is down or up.
fn toggled(pressed: bool) -> Toggled {
    if pressed {
        Toggled::True
    } else {
        Toggled::False
    }
}

/// The control socket's `a11y_tree`: the tree gpui last built for a window,
/// nested the way a client walks it, so a check of a surface's roles and
/// names needs no accessibility bus client. `dump` is
/// `Window::debug_a11y_tree_json`, a flat table of nodes under ephemeral ids;
/// `active` is whether assistive technology is listening, without which gpui
/// builds nothing and a `dump` left from earlier would be stale.
///
/// A node is its `aria` object (gpui's name for a node's role, label, value
/// and states) with its `children` nested and `focused: true` on the one
/// node the platform is told has the focus: the active descendant when a
/// row claims it, the focused element otherwise, the window when the
/// focused element has no node. `outline` is the same tree as indented
/// lines, the form `tools/atspi-probe/dump.py` prints the platform's in.
pub fn tree_report(active: bool, dump: Option<&str>, raw: bool) -> Value {
    let dump = dump
        .filter(|_| active)
        .and_then(|text| serde_json::from_str::<Value>(text).ok());
    let Some(dump) = dump else {
        return json!({"active": active, "tree": Value::Null, "focus": Value::Null, "outline": ""});
    };
    let id = |key: &str| dump.get(key).and_then(Value::as_str);
    let root = id("root");
    let focus = id("active_descendant_focus").or(id("gpui_focus")).or(root);
    let tree = root.map(|root| nest(&dump["nodes"], root, focus, 0));
    let mut lines = Vec::new();
    let mut focused = Value::Null;
    if let Some(tree) = &tree {
        outline(tree, 0, &mut lines, &mut focused);
    }
    let mut report = json!({
        "active": active,
        "frame": dump["frame"],
        "tree": tree,
        "focus": focused,
        "outline": lines.join("\n"),
    });
    if raw {
        report["raw"] = dump;
    }
    report
}

/// One node of gpui's flat table with its children nested under it.
fn nest(nodes: &Value, id: &str, focus: Option<&str>, depth: usize) -> Value {
    let node = &nodes[id];
    let mut out = node
        .get("aria")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    if focus == Some(id) {
        out.insert("focused".into(), json!(true));
    }
    // A table that names a node as its own descendant would never end.
    let children: Vec<Value> = node
        .get("children")
        .and_then(Value::as_array)
        .filter(|_| depth < 64)
        .map(|children| {
            children
                .iter()
                .filter_map(Value::as_str)
                .map(|child| nest(nodes, child, focus, depth + 1))
                .collect()
        })
        .unwrap_or_default();
    if !children.is_empty() {
        out.insert("children".into(), Value::Array(children));
    }
    Value::Object(out)
}

/// The nested tree as one line per node: the role, the name in quotes, then
/// every other property as `key=value`. The focused node (without its
/// children) is left in `focused`.
fn outline(node: &Value, depth: usize, lines: &mut Vec<String>, focused: &mut Value) {
    let Some(map) = node.as_object() else {
        return;
    };
    let mut line = "  ".repeat(depth);
    line.push_str(map.get("role").and_then(Value::as_str).unwrap_or("?"));
    if let Some(label) = map.get("label") {
        line.push_str(&format!(" {label}"));
    }
    let mut rest: Vec<(&String, &Value)> = map
        .iter()
        .filter(|(key, _)| !matches!(key.as_str(), "role" | "label" | "children" | "on_action"))
        .collect();
    rest.sort_by_key(|(key, _)| key.as_str());
    for (key, value) in rest {
        line.push_str(&format!(" {key}={value}"));
    }
    lines.push(line);
    if map.contains_key("focused") {
        let mut own = map.clone();
        own.remove("children");
        *focused = Value::Object(own);
    }
    for child in map
        .get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        outline(child, depth + 1, lines, focused);
    }
}
