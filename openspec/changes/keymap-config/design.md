## Context

### Inventory of the keys today (read from the code on 2026-12-03; not yet checked by running the app)

| Region | Key | Action | Code |
| --- | --- | --- | --- |
| whole window | `Tab`, `Shift+Tab` | move focus | `keyboard.rs:9`, `shell.rs:257` (gpui actions) |
| history list | `Up`, `Down` | previous or next commit | `repo_view.rs:384` |
| files of a commit | `Up`, `Down` | previous or next file | `detail.rs:157` |
| branch list | `Up`, `Down` | previous or next branch | `branches.rs:911` |
| branch list | `Enter` | check out | `branches.rs:916` |
| branch list | `Delete` | delete, with a question | `branches.rs:917` |
| branch list | `F2` | rename | `branches.rs:918` |
| branch list | `Insert` | create a branch at the current commit | `branches.rs:919` |
| Staged and Unstaged lists | `Up`, `Down` | previous or next file | `working.rs:1001` |
| Staged and Unstaged lists | `Space` | stage or unstage | `working.rs:1003` |
| Unstaged list | `Delete` | discard, with a question | `working.rs:1005` |

Keys that come from `gpui-component` and not from the app: `Enter` and `Space` on a focused `Button`; the text editing keys in an input; `Shift+Up` and `Shift+Down` to select diff lines (to be checked).

### Menu items with no key (the gaps)

`Discard all changes`, `Remove all untracked files` (Unstaged header menu); `Create branch here` (commit row, branch row); `Discard this hunk` (diff menu). The tab bar has no key (follow-up 8.17).

### The pattern today

There is no central place. A key is a string in an `on_key_down` closure. The same `Step::from_key` helper is called from three files. `README.md` repeats the keys by hand.

## Decisions (D2, D3, D4 confirmed by the user on 2026-12-03)

### D1. Actions, contexts, and one table

Each action is a gpui action (`actions!`). Each region sets a `key_context` (for example `BranchList`, `ChangesList`, `HistoryList`). One table in `keymap.rs` maps action name, context, and default key. The regions use `on_action` and no longer read key strings (principle: model-the-domain, one rule in one structure).

### D2. What "keymap off" turns off (confirmed)

It turns off every key the app owns (the table in D1, including `Tab` focus movement). It keeps the text editing keys of the inputs, because a text box without arrows and backspace is broken, not mouse-only. `Enter` and `Space` on a `Button` come from `gpui-component`; whether the app can turn them off is not known (to check in the design review). If it cannot, the README states it.

### D3. Config format (confirmed by the user on 2026-12-03)

A plain text file `keymap.txt` in `%LOCALAPPDATA%\git-win-wsl-gui\`, one `name = key` line, with no new crate. The user confirmed the format on one condition: the keymap file stays apart from the files of the program itself. `tabs.txt` and `window.txt` are state that the app writes. `keymap.txt` is a setting that only the user writes: the app reads it and never writes it. Later settings get their own file (follow-up 8.38). Example:

```
enabled = true
branch.checkout = enter
branch.rename = f2
working.discard = delete
```

Alternative: TOML with the `toml` crate (a new dependency; nested tables).

### D4. A bad line (confirmed)

The app reads the file at start only. A line with an unknown action, an unknown key, or a key that two actions in one context share is ignored. The default key stays for that action, and the app writes the reason to `app.log`. The app does not stop (principle: boundary-discipline). The app writes no config file itself; the README documents the names.

### D5. A test for the README

A test compares the Keyboard table in `README.md` with the default table, so the document cannot drift (principle: prove-it-works).

### D6. Order of work (slices)

1. `keymap.rs`: table, parser of the config, tests (pure, no UI).
2. Move the branch list, then the Changes lists, then the history and file lists to actions. Each step ends with a check by hand.
3. The 4 gap keys.
4. The keymap-off switch.
5. Tab keys (8.17).
6. README and the README test.

## Risks

- gpui `key_context` and focus: a list receives its keys only while it has focus. The current behavior must stay. The check by hand covers each list.
- The default for a gap key can clash with the keys of Windows or of the text inputs (`Ctrl+...`). The defaults are chosen in the design review of slice 3.
- A user who removes a key and forgets the action has no way back except editing the file. A line `enabled = false` is the one switch for the whole map.
