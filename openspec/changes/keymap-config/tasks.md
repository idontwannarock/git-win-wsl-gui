## 1. Slice: the keymap as data (app, no UI)

- [ ] 1.1 Red then green: `crates/app/src/keymap.rs` holds the table (action name, default key, regions), the list of valid key names, the normalizer of a key, and the parser of `keymap.txt`. Tests: the default table has no clash in one group; a changed key; `none`; `enabled = false`; `enabled = flase`; a BOM; a file that is not UTF-8; an unknown action; an unknown key (`entr`); `shift-ctrl-x` equals `ctrl-shift-x`; a swap of two keys in both line orders; a clash; a region key against a window key.
- [ ] 1.2 The app reads `%LOCALAPPDATA%\git-win-wsl-gui\keymap.txt` at start, registers keys with `KeyBinding::load`, writes the reasons of ignored lines to `app.log`, and never writes the file. Check by hand with a file that has a bad line.

## 2. Slice: move the lists to actions (blocked by 1)

- [ ] 2.1 Branch list: gpui actions and `key_context`, then delete the `on_key_down` block in `branches.rs`. Check by hand: `Up` `Down` `Enter` `Delete` `F2` `Insert`, and the same keys do nothing in another list.
- [ ] 2.2 Staged and Unstaged lists (`working.rs`), `UnstagedList` as its own context. Check by hand: `Up` `Down` `Space` `Delete`.
- [ ] 2.3 History list and files list (`repo_view.rs`, `detail.rs`). Check by hand: `Up` `Down`.
- [ ] 2.4 `Tab` and `Shift+Tab` come from the keymap table; remove `keyboard.rs` `bind`.

## 3. Slice: the keys that are missing (blocked by 2)

- [ ] 3.1 Choose the default keys for `Discard all changes`, `Remove all untracked files`, and `Create branch here`. A design review checks them against the keys of Windows and of the text inputs. Write the result in the design.
- [ ] 3.2 Red then green for each action, then check by hand that each asks the same question as its menu item and acts on the selected row.

## 4. Slice: the switch (blocked by 2)

- [ ] 4.1 `enabled = false` registers no key of the keymap. Try to unbind the navigation keys of the `Diff` context. Check by hand: the mouse does everything, the text inputs keep their editing keys, and test the two library claims of design D2 (`Enter` and `Space` on a focused button; the keys of the `Diff` context). Write the results in the design and the README.

## 5. Slice: documents and final checks (blocked by 3, 4)

- [ ] 5.1 `README.md` Keyboard section: a table with the columns name, key, and region; the file `keymap.txt` with its lines; the switch; the keys that stay on. A test compares the columns name and key with the default table.
- [ ] 5.2 `openspec/follow-ups.md`: 8.36 done. Run `cargo test`, `cargo clippy -- -D warnings`, `cargo build --release`, `openspec validate --specs`.
