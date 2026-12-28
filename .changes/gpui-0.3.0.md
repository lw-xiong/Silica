### feat(ui): move to gpui 0.3.0 — AccessKit in the dependency tree

- `gpui`, `gpui_platform` and `gpui_http_client` (as `http_client`) now come from the 0.3.0 releases instead of the pinned Zed commit; `accesskit` is a workspace dependency.
- Window opening is a task in 0.3 (`open_window` returns `Task<Result<WindowHandle>>`): the main window opens from a spawned task and the rest of startup runs in it; Help, Vaults, Quick Capture, Task Dashboard and popouts return their tasks and the workspace awaits them before storing the handle.
- `IntoElement` is blanket-implemented for `Element`: the hand-written impls for `Scaled`, `EditorElement`, `FormulaElement`, `Overlay`, `frame::Frame` and `pages::Pages` are gone.
- Runtime bindings go through `KeyBinding::load` (the dynamic keymap API) since `KeyBinding::new` now takes `&'static str`; runtime keystrokes go through `Keystroke::parse_with_os`.
- `ScrollWheelEvent` → `ScrollEvent` (adds `source`), `on_scroll_wheel` → `on_scroll`, `PlatformInput::ScrollWheel` → `Scroll`, `BoxShadow::inset`, `flex_shrink` takes its factor, `paint_image` takes the image bounds, `WindowTextSystem` is `Rc` in the window.
