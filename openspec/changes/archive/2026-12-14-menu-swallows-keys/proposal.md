## Why

A key that the right-click menu does not bind reaches the list behind it. Reproduced on 2026-12-09 with the release exe and real keys: select `topic` in the branch list, right-click `wip`, press `Delete`. The dialog "Delete topic?" opens for the selected row, not for `wip`, and the menu stays on screen. `F2` opens "Rename topic", `insert` opens "New branch". The user cannot tell that the keys act on another row than the menu.

Cause: the menu (`PopupMenu` of gpui-component) is a child of the element that opens it, so the key context of the list stays in the dispatch path. The menu binds only `up`, `down`, `left`, `right`, `enter`, `escape`. Every other key falls through to the bindings of the list or the window.

## What Changes

- While a menu is open, every key of the app keymap that the menu does not bind itself does nothing, and the menu stays open. This covers the list keys and the keys of the region `Window` (`ctrl-w`, `ctrl-t`, `tab`, `ctrl-tab`, `ctrl-,`).
- The keys are derived from the current keymap, so a key that the user rebinds is covered at once, and a rebind drops the old ones.
- With the keymap off nothing changes (the app binds no key).

## Capabilities

### Modified Capabilities
- `keyboard`: a menu that is open swallows the keys of the app keymap.

## Impact

- `crates/app/src/keymap.rs`: `swallowed_by_menu`, `menu_unbindings`, `menu_keys`, `is_menu_context`; `key_bindings` adds the bindings; `kept_library` treats them as the bindings of the app.
- `openspec/specs/keyboard/spec.md`: one requirement.
- `openspec/follow-ups.md`: the menu pass-through of 8.40 done.
