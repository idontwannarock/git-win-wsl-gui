## 1. Pure keymap functions (test first, one test then one change)

- [x] 1.1 Add the action `settings.open` (`ctrl-,`, Window) to TABLE and the README Keyboard table; the README row test and the "20 rows" test pass
- [x] 1.2 `Refusal` enum and `Keymap::set_key(name, key, library)`: accept a free key, refuse an action clash, refuse a library clash, accept the key the row already has; `change_key` and `change_enabled` save first and apply on success
- [x] 1.3 `edit(text, name, value) -> String`: replace the last good line, append when missing, keep comments, blank lines, unknown lines, and the BOM; works for `enabled`
- [x] 1.4 `save(path, text)`: temp file in the same folder, rename over the file, create the folder, report an error when it cannot write
- [x] 1.5 `kept_library` keeps the bindings that are not ours (the 20 actions and the `NoAction` of `library_unbindings` are ours); a test that the not-ours bindings are equal before and after

## 2. Live apply

- [x] 2.1 `rebind(keymap, cx)` with `cx.key_bindings()`, `clear_key_bindings`, `bind_keys`
- [x] 2.2 `Shell`: gear button next to `+`, handler for `settings.open`, open the dialog

## 3. The dialog

- [x] 3.1 List of 20 rows, `Switch` for `enabled`, key box per row
- [x] 3.2 Recording with `cx.intercept_keystrokes`; `Escape` and outside click cancel; refusal message on the row
- [x] 3.3 Right-click menu `Clear` and `Reset to default`
- [x] 3.4 Save first, apply on success, error on the row on failure

## 4. Verify

- [x] 4.1 `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate --specs`
- [x] 4.2 Hand check with real keys: gear and `ctrl-,` open; record a free key; record `ctrl-w` is refused; `Escape` cancels; `Clear`; `Reset to default`; switch off and on; restart keeps the keys; a comment in `keymap.txt` survives; the Open Questions of `design.md` are answered

## 5. Docs

- [x] 5.1 README section for the settings screen; `openspec/follow-ups.md` 8.38 and 8.40 notes

## 6. Review fixes

- [x] 6.1 One rule for the library clash: `library_contexts` serves `set_key` and `library_clashes`
- [x] 6.2 `change_key` and `change_enabled` take `&Keymap` and return the new keymap; one clone less; `set_enabled` and its test removed; the write of `edited` in `set_key` removed
- [x] 6.3 A missing folder of `keymap.txt` shows its error (it was removed at once for a recording row, and silent for the switch); the error of the switch has its own field; a new recording clears the old messages
- [x] 6.4 `kept_library` builds its lists once; tests call `set_key` directly
- [x] 6.5 Known and accepted: a hand-edited `keymap.txt` with a clash (`branch.rename = f3` and `branch.checkout = f3`) is reverted in memory at start, but the line of the other action stays in the file. A change in the dialog edits only its own line, so after a restart the other action may get the key the dialog never showed
