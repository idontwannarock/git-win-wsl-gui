## Why

A key of the region `Window` (`ctrl-tab`, `ctrl-shift-tab`, `ctrl-w`, `ctrl-t`, `ctrl-,`, `Tab`, `Shift+Tab`) does nothing when the focused element is no longer shown. Reproduced on 2026-12-08 with the debug exe and real keys: select `topic` in the branch list, press `F2`, click `Cancel`; then `ctrl-tab` does not change the tab. After a click in the empty area of the window, `ctrl-tab` works.

Root cause: the input of the rename box had the focus and is gone from the frame after the box closes, so no focused element is shown. `gpui-pre` 0.3.12 then starts the key dispatch at the root node (`focus_node_id_in_rendered_frame` in `window.rs`). The handlers of these keys sit on the root div of `Shell`, which is a child of the root node, so they are not in the dispatch path.

## What Changes

- `Shell` gives the focus back to the closest element that is still shown (the active tab, or itself when there is no tab) when the focused element leaves the window and no dialog is open (`on_focus_lost`).

## Capabilities

### Modified Capabilities
- `keyboard`: the keys of the region `Window` also work when no element has the focus.

## Impact

- `crates/app/src/shell.rs`: one `on_focus_lost` listener in `Shell::new`.
- `openspec/specs/keyboard/spec.md`: one requirement.
- `openspec/follow-ups.md`: 8.41 done.
