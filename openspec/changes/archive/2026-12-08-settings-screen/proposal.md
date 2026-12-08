## Why

The user can change a key only by hand in `keymap.txt`. The user must know the action names and the key syntax, must restart the app, and sees a bad line only in `app.log`. A settings screen removes all four problems. It also closes the follow-up 8.40 items "readable report" and "refusal instead of warning".

## What Changes

- A gear button at the right end of the tab bar (next to `+`) and a new action `settings.open` (default key `ctrl-,`, region Window) open a dialog over the main window.
- The dialog lists all actions of the keymap (20 rows, same order as the README table). Each row shows the name and the current key. A click on the key box starts recording; the next key combination becomes the new key. `Escape` cancels.
- A right-click menu of a row has `Clear` (key `none`) and `Reset to default`. A switch at the top turns `enabled` on and off.
- A key that another action uses, or that a UI library binds, is refused in the dialog with the name of the owner.
- A change is saved to `keymap.txt` first. When the save works, the key is rebound at once. When the save fails, the row shows the error and nothing changes.
- The app writes `keymap.txt` for the first time. Only the changed line is replaced or appended; comments, blank lines, and lines the app does not know stay.

## Capabilities

### New Capabilities
- `settings-screen`: the dialog, the recording of a key, the refusal of a clash, the save, and the live rebind.

### Modified Capabilities
- `keyboard`: the keymap gains the action `settings.open`; the app now writes `keymap.txt`; a change is applied while the app runs.

## Impact

- `crates/app/src/keymap.rs`: new action, edit functions, atomic save, rebind function.
- `crates/app/src/shell.rs`: gear button, `settings.open` handler.
- New `crates/app/src/settings.rs`: the dialog.
- `README.md`: Keyboard table row, a short section for the settings screen.
- `openspec/specs/keyboard/spec.md`, new `openspec/specs/settings-screen/spec.md`.
