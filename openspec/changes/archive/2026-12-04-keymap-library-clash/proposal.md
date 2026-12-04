## Why

Follow-up 8.40, first part. `keymap-config` checks only a clash between two keys of the app. A key that the user sets in `keymap.txt` can also be a key that the UI libraries bind. When both run, the user sees a surprise and `app.log` says nothing. The user chose (2026-12-04) to read the library keys from gpui at start, not to keep a fixed list in the code.

## What Changes

- At start, after the libraries registered their keys, the app reads every key binding that gpui holds. For each key that the user changed in `keymap.txt`, the app writes one line to `app.log` when a library binding has the same key. The line names the action, the key, and the library context.
- The app still binds the key. The line is a warning, not a refusal (the app cannot tell whether the library context is in the focus path of the region).
- The default keys give no line. They were checked by reading the library source (design D1).
- The README says which keys of Windows and of the desktop the app never receives.

Not in this change (stays in follow-up 8.40):
- A report that the user can read in the app (needs the settings screen, follow-up 8.38).
- `Enter` and `Space` on a focused button with the keymap off, and `Shift+Tab`: the hand-check tool cannot press them.
- A refusal of a key. A warning is enough until a user loses a key to it.

## Impact

- `crates/app/src/keymap.rs`: a function that finds the clashes, and the code that reads the bindings from gpui.
- `crates/app/src/main.rs`: one call after `gpui_component::init`.
- `README.md`: the Keyboard section (the log line, the keys of Windows).
- Spec `keyboard`: one new requirement.
- `openspec/follow-ups.md`: 8.40 shrinks to what stays open.
