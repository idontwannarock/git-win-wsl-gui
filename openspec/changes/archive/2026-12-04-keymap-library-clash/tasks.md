## 1. Slice: the check

- [x] 1.1 Red then green: `library_clashes(keymap, library)` in `crates/app/src/keymap.rs` (pure). Tests: a changed key that equals a library key gives one line with the action, the key, and the context; several contexts of one key give one line; the default keymap gives no line; a changed key that no library binds gives no line; a key with another modifier order (`Shift-Ctrl-X` typed, `ctrl-shift-x` bound) still matches; a removed key (`none`) gives no line. Red: `cannot find function library_clashes`; later red for the one-line rule: `left: 2, right: 1`.
- [x] 1.2 Red then green: `library_key(binding)` turns a gpui `KeyBinding` into a context name and a normal-form key, and returns `None` for a binding with more than one keystroke or with the platform modifier. Tests use `KeyBinding::new`. Green: 190 app tests passed, clippy clean. Not tested: a binding with the function modifier (no way to write it with `KeyBinding::new` known).
- [x] 1.3 `main` calls `keymap::record_library_clashes` after `gpui_component::init` and before `bind_keys`; it writes each line with `trace::record`. No unit test calls it (needs an `App`); the hand check (3.1) covers it.

## 2. Slice: README and follow-up

- [x] 2.1 README Keyboard section: the log line for a changed key that a library binds; the keys of Windows that the app may never receive; the right-click menu note; `ctrl-c` of the library `Root` stays on with the keymap off. The test of the table stays green.
- [ ] 2.2 `openspec/follow-ups.md`: 8.40 keeps only what is open.

## 3. Slice: check by hand

- [x] 3.1 Result in design D1 (hand check). Debug exe, `rd-repo`, a `keymap.txt` with `branch.rename = enter`: `app.log` has the line. Open the right-click menu of a branch row and press `Down`, `Enter`, `Delete`: write what the menu and the list do (answers the risk of D1). Write the result in design D1.
- [x] 3.2 Results: 190 app tests and 312 gitcore tests passed; clippy clean; `cargo build --release` finished; `openspec validate --specs` 10 passed. `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate --specs`, then archive.
