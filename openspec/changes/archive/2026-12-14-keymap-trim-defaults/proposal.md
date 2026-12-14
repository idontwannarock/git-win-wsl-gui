## Why

The keymap gives a default key to every action, even to rare ones whose key is hard to remember or to press: `Insert` (no such key on many laptops), `ctrl-b`, and four `ctrl-shift` chords. The keys that are easy to remember and to press should stay free for the actions that the user needs often. The manual-features roadmap (follow-ups 8.42) adds many more actions, and the same rule must apply to them: only the frequent actions get a default key.

## What Changes

- `Row.key` becomes `Option<&'static str>`: an action may have no default key.
- Six actions lose their default key: `branch.create` (`insert`), `branch.create_here` (`ctrl-b`), `working.discard_all` (`ctrl-shift-d`), `working.remove_untracked` (`ctrl-shift-u`), `working.discard_hunk` (`ctrl-shift-h`), `working.discard_lines` (`ctrl-shift-l`). Their right-click menu items still work, and the user can give them a key in the settings screen or in `keymap.txt`.
- The 14 other actions keep their keys.
- The README table shows `none` for an action without a default key.

## Capabilities

### Modified Capabilities
- `keyboard`: an action may have no default key; the menu actions have no default key; new requirement "Only the frequent actions have a default key".
- `branches`: the create box opens with the key of `branch.create`, which has no default key.
- `ui-theme`: "Keyboard access" says that the user can give every action a key, and lists the default keys that remain.
- `settings-screen`: `Reset to default` writes `none` for an action without a default key.

## Impact

- `crates/app/src/keymap.rs`: `Row.key`, the table, the revert of a clash, `set_key`, `decode`, `library_clashes`, tests.
- `crates/app/src/settings.rs`: `reset` for a row without a default key.
- `README.md`: the key table and three sentences that named the removed keys.
- A user who used one of the six keys loses it, unless `keymap.txt` already names the action. The app is at 0.x.
