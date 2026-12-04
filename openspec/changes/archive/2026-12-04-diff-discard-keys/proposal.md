## Why

Follow-up 8.39. `Discard this hunk` and `Discard selected lines` (right-click menu of the diff in the Changes tab) are the last menu items with no key. `Discard selected lines` already acts on the selection of the diff, so a key is easy. `Discard this hunk` acts on the hunk under the mouse pointer, so it has no keyboard target.

## What Changes

- New region `ChangesDiff` (the diff of the Changes tab) in the keymap, with two actions: `working.discard_hunk` = `ctrl-shift-h` and `working.discard_lines` = `ctrl-shift-l`.
- The target of `working.discard_hunk` from the keyboard is the hunk that holds the earlier end of the selection of the diff. The key does nothing without a selection. The menu item still acts on the hunk under the pointer.
- Both keys ask the same question as the menu items, and refuse while a git command runs and for a file that cannot be restored (same rules as the menu items).
- The README table gets the two rows.

Not in this change:
- A cursor line or a "current hunk" marker in the diff. The libraries give a selection (`DiffState::selected_lines`) and no cursor.
- Keys for the tab bar (follow-up 8.17).

## Impact

- `crates/app/src/keymap.rs`: region, 2 actions, 2 rows.
- `crates/app/src/working.rs`: wrapper of the diff gets the context and 2 handlers; one pure function that the hover and the selection share.
- `README.md`: Keyboard table.
- Spec `keyboard`: the menu-items requirement covers the two diff items.
- `openspec/follow-ups.md`: 8.39 done.
