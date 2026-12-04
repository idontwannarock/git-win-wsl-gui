## Context

### Inventory of the keys today (read from the code on 2026-12-03; two reviews agree that no key of the app is missing; not yet checked by running the app)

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

Keys that the UI libraries own and the app does not bind:
- `Enter` and `Space` on a focused element that has `on_click` (a `Button` and others). gpui handles them in the element, not in a key binding (`gpui` `div.rs`, found by the correctness lens).
- The text editing keys of the inputs.
- The keys of the `Diff` context, bound in `gpui_component::init`: `up down left right pageup pagedown home end shift-up shift-down ctrl-c ctrl-a` (`gpui-component` `diff/mod.rs`, found by the correctness lens).

### Menu items with no key

`Discard all changes`, `Remove all untracked files` (Unstaged header menu); `Create branch here` (commit row, branch row); `Discard this hunk` and `Discard selected lines` (diff menu). The tab bar has no key (follow-up 8.17). This change gives keys to the first three. The diff items are follow-up 8.39.

### The pattern today

There is no central place. A key is a string in an `on_key_down` closure. The same `Step::from_key` helper is called from three files. `README.md` repeats the keys by hand.

## Decisions (D2, D3, D4 confirmed by the user on 2026-12-03)

### D1. Actions, regions, and one table

Each action is a gpui action (`actions!`). Each region sets a `key_context`: `BranchList`, `HistoryList`, `FilesList`, `StagedList`, `UnstagedList` (own context, because `Delete` differs from the Staged list). One row of the table is one action name with its default key and the regions where it works. Rows today:

| Action name | Default key | Regions |
| --- | --- | --- |
| `focus.next`, `focus.previous` | `tab`, `shift-tab` | whole window |
| `list.previous`, `list.next` | `up`, `down` | all 5 lists |
| `branch.checkout`, `branch.delete`, `branch.rename`, `branch.create` | `enter`, `delete`, `f2`, `insert` | `BranchList` |
| `working.toggle` | `space` | `StagedList`, `UnstagedList` |
| `working.discard` | `delete` | `UnstagedList` |
| `working.discard_all` | `ctrl-shift-d` | `UnstagedList` |
| `working.remove_untracked` | `ctrl-shift-u` | `UnstagedList` |
| `branch.create_here` | `ctrl-b` | `BranchList`, `HistoryList` |

The three last rows give a key to the menu items that had none. Why these keys: `ctrl-shift-d` is Discard, `ctrl-shift-u` is Untracked, `ctrl-b` is Branch. Each is a chord with `ctrl`, so a stray plain key cannot start it, and the two destructive ones open the same question as the menu item (nothing is lost without the second click). `Delete` stays the key of one file. The keys of Windows `ctrl-alt-delete`, `shift-delete`, `ctrl-insert`, and `shift-insert` are not used. `branch.create_here` starts at the selected branch (a local or a remote one) in the branch list and at the selected commit in the history list; `Insert` (`branch.create`) still starts at the current commit.

Not checked: the three keys against the keys of Windows, of the desktop, and of the UI libraries, by running or by a list. The three regions have no text input inside them, but this is a statement from reading the code. This check is follow-up 8.40.

A row holds a function that builds its gpui action (a type, so a wrong action is a compile error), and a region has one context name (`Region::context`) that the table and the UI code both use. A binding matches the exact key with the exact modifiers: `Shift+Down` or `Ctrl+Space` in a list does nothing now, where the old `on_key_down` code read only the key name and took them too (accepted: a modifier was never a promised key, and a user can bind `shift-down` to an action in `keymap.txt`). One name changes the key in every region of its row; a key for only one list is not possible (accepted: the simpler file, and the shared `Step` code stays). The regions use `on_action` and no longer read key strings (principle: model-the-domain).

### D2. What "keymap off" turns off (confirmed; answers from the reviews)

It turns off every key the app binds (the table in D1, `Tab` and `Shift+Tab` included). It keeps:
- The text editing keys of the inputs: an input without arrows and `Backspace` is broken, not mouse-only.
- `Enter` and `Space` on a focused element with `on_click`. The app cannot turn them off with a key binding. The README says so.
- `ctrl-c` and `ctrl-a` of the `Diff` context (copy and select all are not navigation).

Results of slice 4 (checked by running the debug exe on 2026-12-03):
- The navigation keys of the `Diff` context (`up down left right pageup pagedown home end shift-up shift-down`) can be turned off. When the keymap is off, the app registers a `NoAction` binding for each of them in the context `Diff`, after `gpui_component::init`. A `NoAction` binding at the same depth and the same source rank hides the library binding (gpui `keymap.rs`, `resolve_bindings_for_input`). By hand: with the keymap on, `PageDown` twice scrolls the diff of a 150-line file to line 56; with the keymap off, the diff stays at the top. A unit test checks the same on a `gpui::Keymap` that holds stand-ins for the library bindings, so a new navigation key in a later version of `gpui-component` needs a new look at `diff/mod.rs`.
- The library has its own `Tab` and `Shift+Tab`: `gpui-base` binds them in the context `Root` (`root.rs:44`). With only the table off, `Tab` still moved the focus, from a list and from a text input, and `focus.next = none` would not have removed it. The app now always registers `NoAction` for `tab` and `shift-tab` in `Root`, with the keymap on or off. When the keymap is on, the own binding of the table (no context) still runs: a unit test checks that it is the only match. By hand: with the keymap off, `Tab` does nothing in the Unstaged list and in the commit box; with the keymap on, `Tab` moves the focus; with `focus.next = f6`, `Tab` does nothing and `F6` moves the focus. `Shift+Tab` was not tried by hand (it has the same code path). No unit test calls `key_bindings` itself (it needs an `App`); only the hand checks cover that line. The own focus keys do not honor a focus trap, which the library `Tab` does for a dialog or a sheet (`gpui-base` `root.rs`); the app has no dialog or sheet today, and the later use of one needs a new look at this.
- The text editing keys stay on with the keymap off. By hand: in the commit box, typing `abcd` and `Backspace` worked.
- `Enter` and `Space` on a focused button are not keys of the table. By hand with the keymap on: `Tab` twice from the Unstaged list focuses `Amend`, `Enter` turns it on, and `Space` turns it off. Not checked with the keymap off: with `Tab` off, a button gets the keyboard focus only from a mouse click, and the hand-check tool (posted messages) does not focus a button by a click, so a keyboard activation could not be tried.

A keyboard user with the keymap off cannot move the focus with `Tab`. This is the meaning of "mouse only". Other library keys that may move the focus (the lists and menus of the library) were not looked for beyond `Root` and `Diff`; follow-up 8.40 covers them.

### D3. Config format (confirmed by the user on 2026-12-03)

A plain text file `keymap.txt` in `%LOCALAPPDATA%\git-win-wsl-gui\`, one `name = key` line, with no new crate. The user confirmed the format on one condition: the keymap file stays apart from the files of the program itself. `tabs.txt` and `window.txt` are state that the app writes. `keymap.txt` is a setting that only the user writes: the app reads it and never writes it. Later settings get their own file (follow-up 8.38). Example:

```
enabled = true
branch.checkout = enter
branch.rename = f2
working.discard = none
```

- `name = none` removes the key of that action.
- `enabled` takes only `true` or `false`, in any letter case (so does `none`). Any other value: the line is ignored and the keymap stays on.
- An ignored line has no effect. With several lines for one action, the last good line wins.
- The app strips a leading BOM. A file that is not valid UTF-8 (for example UTF-16 from PowerShell 5) counts as unreadable: the app logs it and uses the default keymap.

### D4. A bad line (confirmed; details from the reviews)

The app reads the file at start only. A line is bad when it has an unknown action, an unknown key, a bad `enabled` value, or a key clash. The bad line is ignored. The action keeps its default key, and the app writes the reason to `app.log`. The app does not stop (principle: boundary-discipline). The app writes no config file itself; the README documents the names.

- Unknown key: gpui does not reject an unknown key name (`Keystroke::parse` keeps any string as a key). `keymap.rs` owns the list of valid key names (`a` to `z`, `0` to `9`, `f1` to `f12`, `up`, `down`, `left`, `right`, `enter`, `space`, `tab`, `delete`, `insert`, `home`, `end`, `pageup`, `pagedown`, `escape`, `backspace`) and the modifiers (`ctrl`, `shift`, `alt`). The app lowercases a key and sorts the modifiers (`shift-ctrl-x` and `ctrl-shift-x` are one key) before it compares. The app registers keys with `KeyBinding::load`, not `KeyBinding::new` (`new` takes a static string and panics on a bad one). A multi-key sequence is not accepted.
- Clash: the app first applies all lines, then checks the final table, so the result does not depend on the order of the lines, and the user can swap two keys (`branch.checkout = f2` with `branch.rename = enter`). Only the lines that are part of a final clash are ignored. The window-wide keys and the keys of a region are one group: a key may not appear twice in the same group. Otherwise the deeper context would win in gpui and, for example, `branch.checkout = tab` would trap the focus in the branch list.

### D5. The README and its test

The README Keyboard table gets one row per action with the columns name, key, and region. A test compares the columns name and key with the default table. This is a check for the developer, so it is a task and not a requirement of the system (principle: prove-it-works).

### D6. Order of work (slices)

1. `keymap.rs`: table, key names, parser of the file, tests (pure, no UI).
2. Move the branch list, then the Changes lists, then the history and file lists to actions. Each step ends with a check by hand.
3. Choose the 3 default keys and add the 3 actions. The target of an action is the selected row (a menu item acts on the row that was right-clicked).
4. The keymap-off switch, with the check of the library claims in D2.
5. README, the test of the table, and the final checks.

## Risks

- gpui `key_context` and focus: a list receives its keys only while it has focus. The current behavior must stay. The check by hand covers each list.
- The default for a new key can clash with the keys of Windows or of the text inputs. Slice 3 chooses them, and a design review checks them.
- A user who sets keys wrongly can still use the mouse. `enabled = false` is the one switch for the whole map.
- The claims about `Enter` and `Space` on buttons and about the `Diff` keys are not run yet. If slice 4 shows that they are wrong, the README text and D2 change.
