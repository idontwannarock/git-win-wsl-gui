## Why

Follow-up 8.36. The keys of the app are not in one place. Only `Tab` and `Shift+Tab` use gpui actions and `bind_keys`. Every list handles its own keys with string tests (`"delete"`, `"f2"`, and so on) in four files. The `README.md` Keyboard table is kept by hand, and it is wrong: it promises that every action works without a mouse, but 5 menu items have no key. The user cannot change a key. The user cannot turn the keys off.

## What Changes

- One keymap module holds every key of the app: the action names, the default keys, and the region (context) where a key works.
- The user may change the keys in the file `keymap.txt` in `%LOCALAPPDATA%\git-win-wsl-gui\`. The app reads the file at start and never writes it.
- The file has a switch that turns the keymap off. With the switch off, the app works with the mouse only, except for the keys that the UI library owns (see the design, D2).
- The menu items of the lists get a default key: `Discard all changes`, `Remove all untracked files`, `Create branch here`.
- The README Keyboard table lists the action name, the key, and the region. A test compares it with the default keymap.

Not in this change:
- A settings screen (follow-up 8.38) and a reload without a restart.
- Keys for the two discard items of the diff menu (`Discard this hunk`, `Discard selected lines`). They need a "current hunk" for the keyboard, because today the mouse position picks the hunk. Follow-up 8.39.
- Keys for the tabs (follow-up 8.17). It becomes a change of its own: after this change, a new key is one more row in the table.
- The CLI tool for AI agents (follow-up 8.37).

## Impact

- New module `crates/app/src/keymap.rs`. It replaces `keyboard.rs` `bind` and the `on_key_down` blocks in `branches.rs`, `working.rs`, `repo_view.rs`, `detail.rs`.
- New spec `keyboard`.
- `README.md`: the Keyboard section.
- `openspec/follow-ups.md`: 8.36 done, 8.39 new.
