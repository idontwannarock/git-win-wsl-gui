## 1. Slice: the keymap as data (app, no UI)

- [ ] 1.1 Red then green: `crates/app/src/keymap.rs` holds the table (action name, region, default key) and the parser of `keymap.txt`. Tests: default table has no duplicate key in one region; a changed key; `enabled = false`; an unknown action, an unknown key, and a shared key are ignored with a reason.
- [ ] 1.2 The app reads `%LOCALAPPDATA%\git-win-wsl-gui\keymap.txt` at start, writes the reasons of ignored lines to `app.log`, and never writes the file. Check by hand with a file that has a bad line.

## 2. Slice: move the lists to actions (blocked by 1)

- [ ] 2.1 Branch list: gpui actions and `key_context`, then delete the `on_key_down` block in `branches.rs`. Check by hand: `Up` `Down` `Enter` `Delete` `F2` `Insert`, and the same keys do nothing in another list.
- [ ] 2.2 Staged and Unstaged lists (`working.rs`). Check by hand: `Up` `Down` `Space` `Delete`.
- [ ] 2.3 History list and files list (`repo_view.rs`, `detail.rs`). Check by hand: `Up` `Down`.
- [ ] 2.4 `Tab` and `Shift+Tab` come from the keymap table; remove `keyboard.rs` `bind`.

## 3. Slice: the keys that are missing (blocked by 2)

- [ ] 3.1 Choose the default keys for `Discard all changes`, `Remove all untracked files`, `Create branch here`, and `Discard this hunk`. A design review checks them against the keys of Windows and of the text inputs.
- [ ] 3.2 Red then green for each action, then check by hand that each asks the same question as its menu item.

## 4. Slice: the switch (blocked by 2)

- [ ] 4.1 `enabled = false` registers no key of the keymap. Check by hand: the mouse does everything, the text inputs keep their editing keys, and `Enter` and `Space` on a button are the part that the UI library owns (write the result in the README).

## 5. Slice: tab keys (blocked by 2, follow-up 8.17)

- [ ] 5.1 Spec delta of `repo-tabs` and the keys for switching, closing, and opening a tab, in the keymap.

## 6. Slice: documents and final checks (blocked by 3, 4, 5)

- [ ] 6.1 `README.md` Keyboard section: the table, the file `keymap.txt`, the switch. A test compares the table with the default keymap.
- [ ] 6.2 `openspec/follow-ups.md`: 8.36 and 8.17 done. Run `cargo test`, `cargo clippy -- -D warnings`, `cargo build --release`, `openspec validate --specs`.
