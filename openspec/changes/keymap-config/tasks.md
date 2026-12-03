## 1. Slice: the keymap as data (app, no UI)

- [x] 1.1 Red then green: `crates/app/src/keymap.rs` holds the table (action name, default key, regions), the list of valid key names, the normalizer of a key, and the parser of `keymap.txt`. 19 tests: the default table has no clash and every default key is already normal; a changed key; `none`; `enabled = false`, `flase`, `False`; a BOM; a file that is not UTF-8; blank and comment lines; a line without `=`; an unknown action; an unknown key (`entr`); a modifier alone, a sequence, and a doubled modifier; `Shift-Ctrl-X` becomes `ctrl-shift-x`; two spellings of one key; a swap of two keys in both line orders; a clash with a default key; a region key against a window key; one key in two separate regions; a revert that would leave a new clash. Red result: `cannot find type Keymap` and `cannot find function decode`. Green result: 175 app tests passed (156 before), clippy clean.
- [x] 1.2 `main` reads `%LOCALAPPDATA%\git-win-wsl-gui\keymap.txt` at start (`keymap::load`) and writes one line for the keymap and one line per ignored line to `app.log` (`keymap::record`). The app never writes the file. The registration with `KeyBinding::load` moves to slice 2, where the actions exist. By hand (debug exe, `LOCALAPPDATA` set to a temporary folder, a file with 3 bad lines and 3 good lines): `app.log` has `keymap: 10 actions, keys on`, `unknown action branch.fly`, `enabled = flase: use true or false`, and `branch.create = entr: unknown key`; the app starts and runs. Not checked by hand: a missing folder, an unreadable file, a file with a BOM or UTF-16 (the unit tests cover the last two).

- [x] 1.3 Review fixes of slice 1. Correctness lens: (a) `None` and `NONE` were unknown keys, so a user who meant to remove `Delete` kept it; `none`, `true`, and `false` now ignore the letter case. (b) With two lines for one action and a bad second line, the action kept the first line, which the spec read as "default key"; the spec now says that an ignored line has no effect and the last good line wins, with a test. (c) A revert can make a new clash and then reverts that line too; the spec now says so and the test asserts all three results. Design lens: (d) `Binding` copied `Row` and found the default key by the index `TABLE[index]`; `Binding` now holds `row: &'static Row`. (e) The list `changed: Vec<usize>` became the flag `edited` of a binding, and `clashing` returns the involved rows once. (f) `shares_group` is `overlaps`; `decode` and `decode_bytes` are private; `defaults_with` replaces the three copies of "defaults plus a problem". Not done: the links from a row to a gpui action and from a `Region` to a `key_context` name (decide at the start of slice 2, so that no second table appears in `main`). Not done: `read_to_string` instead of `decode_bytes` (the UTF-8 rule stays testable without a file).

## 2. Slice: move the lists to actions (blocked by 1)

- [ ] 2.1 Branch list: gpui actions and `key_context`, registered from the resolved keymap with `KeyBinding::load` (in `main`, after `keymap::load`), then delete the `on_key_down` block in `branches.rs`. Check by hand: `Up` `Down` `Enter` `Delete` `F2` `Insert`, and the same keys do nothing in another list.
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
