## Context

`keymap.rs` decodes `keymap.txt` once at start (`decode`), keeps `Keymap {enabled, bindings, problems}`, and registers the keys with `cx.bind_keys(key_bindings(..))`. gpui has `bind_keys` and `clear_key_bindings` only; there is no call that removes one binding. `KeyBinding` is `Clone`, and `cx.key_bindings().borrow().bindings()` lists all bindings, so the app can copy the keymap, clear it, and add back what it keeps.

## Goals / Non-Goals

**Goals:** edit the keys of the 20 actions in a dialog; apply a change at once; keep hand-written lines of `keymap.txt`; refuse a clash while the user records.

**Non-Goals:** a generic settings framework; other settings (theme, fonts, window); multi-keystroke bindings; editing the regions of an action; import and export of keymaps.

## Decisions

1. **Scope.** The first version is the key editor only. (laziness-protocol)
2. **Entry.** A gear button at the right end of the tab bar and the action `settings.open` (`ctrl-,`, Window). The screen is a `Dialog` (`window.open_dialog`) of gpui-component. `settings.open` is row 20 of TABLE and of the README table.
3. **Apply at once.** One function `rebind(keymap, cx)`: copy all bindings, keep those that are not ours, clear, add the kept ones, then add `key_bindings(keymap, cx)`. A binding is ours when its action type is one of the 20 actions of TABLE, or it is a `NoAction` that `library_unbindings` created. Change, clear, reset, and `enabled` all call this function. (model-the-domain)
4. **Write.** `edit(text, name, value) -> String` replaces the last good line for `name`, or appends `name = value`, and leaves all other lines. `enabled` uses the same function. Reset to default writes the line `name = <default>`, so the file always tells the truth. Save writes a temp file in the same folder and renames it over `keymap.txt`. When the save fails the dialog shows the error on the row, and the in-memory keymap stays. (boundary-discipline)
5. **Record.** Click on the key box sets the dialog state to `Recording(row)`. `cx.intercept_keystrokes` sees every key before an action runs; in that state the callback records the key and calls `cx.stop_propagation()`. `Escape` leaves the state without a change, so `Escape` cannot become a key. A bare modifier does not end the recording. The key text goes through `normalized`.
6. **Clash.** `Keymap::with_key(name, key) -> Result<Keymap, Refusal>` refuses a key that another action in an overlapping region has (`overlaps`), and a key that a UI library binds (the `library_key` rules). The message names the owner. The same check feeds `revert_clashes`, so there is one rule. (model-the-domain, type-system-discipline: `Refusal` is an enum `Action(&'static str)` or `Library(String)`)
7. **Layout.** One scrollable list in TABLE order. A row has the name and a key box. Right-click gives `Clear` and `Reset to default`. A `Switch` for `enabled` is at the top. No per-row buttons. (ui-keep-panels-clean)
8. **`enabled = false`.** The 20 keys are not registered; the gear button still works. A change of `enabled` calls `rebind` too.

## Test seams

- Unit tests, pure: `Keymap::with_key` (accept, refuse an action clash, refuse a library clash, same key on the same row is no clash), `edit` (replace, append, keep comments and unknown lines, last good line, `none`), `rebind` selection of "ours vs not ours" on a list of bindings, atomic save in a temp folder (write, replace, failure when the folder is missing).
- Hand check with real keys (as in 8.17): live rebind, recording, refusal, `Escape`, the dialog opens with `ctrl-,` and the gear, restart keeps the keys.

## Risks / Trade-offs

- Rebind copies library bindings back. If a library binding were lost the UI would lose keys. Mitigation: a test that the count and the action names of the non-ours bindings are equal before and after.
- A user who edits `keymap.txt` by hand while the app runs is not followed; the file is read at start only. The next save in the dialog replaces only its own line.
- The first write of the app into `%LOCALAPPDATA%\git-win-wsl-gui\`. The folder exists when `tabs.txt` or `window.txt` was written; the save creates it when it is missing.

## Open Questions

None open. The three questions of the grill are answered, see "Results of the hand check".

## Decisions found while building

- The key `,` is a valid key (`is_key_name`), so the default `ctrl-,` is already in the normal form.
- A key that is the default of the row is never a library clash. The app ships it, and a "Reset to default" must work. Without this rule `enter`, `up`, `down` could not be restored.
- The library keys that the check compares are taken from the bindings that are not ours (`kept_library`). Without this the keys that the app registered would clash with themselves after the first rebind.
- A `keymap.txt` that is not valid UTF-8 is not overwritten (the write fails with `InvalidData`).
- "Ours" is decided by the action type (one of TABLE) or by a `NoAction` at the same keystroke and context as one of `library_unbindings`. No marker is needed.
- The current keymap is a gpui global (`keymap::Current`); the dialog clones it, changes the clone, and sets the global only after the save works.
- `revert_clashes` keeps its own loop. It already shares `overlaps` with `set_key`.

## Results of the hand check

Debug app, own `LOCALAPPDATA`, pointer clicks and single keys through `PostMessage`, chords through `cua-driver` foreground SendInput.

- NoAction ours vs library: after several rebinds the arrow keys, `Backspace`, and the text of the commit box still work; the library `Diff` and `Input` keys are kept.
- Live rebind: with `branch.rename` set to `f4` in the dialog, `F3` (the key at start) does nothing and `F4` opens the rename box, with no restart. With `Keys on` off, `F4` does nothing, and on again it works. The same with a chord: `ctrl-shift-x` recorded in the dialog renames at once.
- Recording: `Enter` refused ("enter is used by branch.checkout"); `ctrl-w` refused ("ctrl-w is used by tab.close") and no tab closed; `ctrl-c` refused ("a UI library (Input, TextView, Root, Diff)"); `ctrl-,` refused ("used by settings.open"). `Escape` cancels and the dialog stays open. A click on the backdrop while recording closes the dialog, and the next keys are not swallowed.
- `Dialog` keys: `Escape` is taken by the recorder first (the interceptor runs before the action), so the dialog does not close while recording.
- With the dialog open, `ctrl-w` and `ctrl-t` do nothing (the dialog has the focus outside the shell).
- `ctrl-,` opens the dialog with the real key. `cua-driver` sends `comma` as `c`: pass the character `,`.
- A long refusal message pushed the key box out of the dialog in the first build; the message now has its own line under the row.
- Not checked: the layout with two keyboard layouts, global hotkeys of other programs, the save error in the dialog on a real full disk (a unit test covers the failure).
