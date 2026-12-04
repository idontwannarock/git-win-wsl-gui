## Why

Follow-up 8.17. The tab bar works with the mouse only. A keyboard user cannot switch, close, or open a tab. The keymap (archived `keymap-config`) makes a new key one more row in the table.

## What Changes

- Four actions in the keymap, region `Window` (they work everywhere): `tab.next` = `ctrl-tab`, `tab.previous` = `ctrl-shift-tab`, `tab.close` = `ctrl-w`, `tab.open` = `ctrl-t`.
- `tab.next` and `tab.previous` wrap around at the ends. `tab.close` closes the active tab. `tab.open` opens the folder picker, like the `+` button.
- With one tab or none, `tab.next` and `tab.previous` do nothing. With no tab, `tab.close` does nothing.
- The README table and the Tabs section list the keys.

Not in this change:
- `Ctrl+1` to `Ctrl+9` (jump to a tab). Nothing asked for it; one more row in the table later.
- Drag to reorder tabs (8.18).

## Impact

- `crates/app/src/keymap.rs`: 4 actions and rows.
- `crates/app/src/tab_list.rs`: one pure function for the neighbor tab with wrap-around.
- `crates/app/src/shell.rs`: 4 handlers.
- `README.md`: Keyboard table and Tabs section.
- Spec `repo-tabs`: one new requirement. Follow-up 8.17 done.
