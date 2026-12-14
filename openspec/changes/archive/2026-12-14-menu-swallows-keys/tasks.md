## 1. Fix

- [x] 1.1 Tests in `keymap.rs` for `swallowed_by_menu` and for `kept_library` dropping the `NoAction` bindings in `PopupMenu`.
- [x] 1.2 `swallowed_by_menu`, `menu_unbindings`, `menu_keys`, `is_menu_context`; `key_bindings` adds the bindings; `kept_library` treats them as its own.

## 2. Check

- [x] 2.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate --specs`.
- [x] 2.2 Release exe, real keys: select `topic`, right-click `wip`, `Delete`, `F2`, `insert`, `ctrl-b`, `space` do nothing and the menu stays (before the fix: dialogs opened).
- [x] 2.3 Same menu: `ctrl-w`, `ctrl-tab`, `ctrl-t`, `ctrl-,`, `Tab` do nothing (3 tabs stay, the active tab stays, no dialog). The first build failed here (`ctrl-w` closed a tab); fixed by adding the bindings last.
- [x] 2.4 Same menu: `Down`, `Down`, `Enter` runs `Rename` for `wip`; after `Escape`, `Delete` opens "Delete topic?".
- [x] 2.5 A menu of the working list (right-click a file): `Delete` and `space` do nothing.

## 3. Docs

- [x] 3.1 `openspec/follow-ups.md`: 8.40 menu pass-through done, with the check.
