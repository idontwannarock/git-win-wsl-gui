## Why

Follow-up 8.36. The keys of the app are not in one place. Only `Tab` and `Shift+Tab` use gpui actions and `bind_keys`. Every list handles its own keys with string tests (`"delete"`, `"f2"`, and so on) in four files. The `README.md` Keyboard table is kept by hand, and it is wrong: it promises that every action works without a mouse, but 4 menu items have no key. The user cannot change a key. The user cannot turn the keys off.

## What Changes

- One keymap module holds every key of the app: the action names, the default keys, and the context (the region) where a key works.
- The user may change the keys in a config file in `%LOCALAPPDATA%\git-win-wsl-gui\`. The app reads the file at start.
- The config file has a switch that turns the keymap off. With the switch off, the app works with the mouse only.
- Every action that has a right-click menu item gets a default key. This closes the gaps: `Discard all changes`, `Remove all untracked files`, `Create branch here`, `Discard this hunk`.
- The keys for tabs (follow-up 8.17) join the same keymap.
- A test compares the `README.md` Keyboard table with the default keymap.

Not in this change: a settings screen (follow-up 8.38), a reload without a restart, keys for text editing in the inputs, the CLI tool for AI agents (follow-up 8.37).

## Impact

- New module `crates/app/src/keymap.rs`. It replaces `keyboard.rs` `bind` and the `on_key_down` blocks in `branches.rs`, `working.rs`, `repo_view.rs`, `detail.rs`.
- New spec `keyboard`. Spec `repo-tabs` gets the tab keys in slice 5 (its delta is written then).
- `README.md`: the Keyboard section.
- `openspec/follow-ups.md`: 8.36, 8.17.
