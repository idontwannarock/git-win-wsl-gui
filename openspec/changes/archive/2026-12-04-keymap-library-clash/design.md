## Context

Found by reading the source of `gpui-base` 0.10.0 and `gpui-component` 0.10.0 on 2026-12-04:
- No library binding uses `ctrl-b`, `ctrl-shift-d`, or `ctrl-shift-u` (a search for `ctrl-`, `secondary-`, and `cmd-` forms of the three keys found nothing).
- `Root` binds `ctrl-c` (copy, `root.rs:49`). The app binds no `ctrl-c`.
- `PopupMenu` (the right-click menu) binds `enter`, `escape`, `up`, `down`, `left`, `right` (`popup_menu.rs:29-34`). `enter`, `up`, and `down` are also default keys of the app.
- gpui lets the app read every registered binding: `cx.key_bindings().borrow().bindings()` (`app.rs:2744`, `keymap.rs:89`). A binding has `keystrokes()` and `predicate()` (`keymap/binding.rs:127,137`).

## Decisions

### D1. Warn about the keys that the user changed (not about the defaults)

The user chose to read the library keys from gpui. The check runs once at start, after `gpui_component::init` and before the app registers its own keys, so the list holds only library keys.

Only a key that the user changed in `keymap.txt` counts: an accepted line whose key differs from the default key of the action. A line that repeats the default key does not count, and nothing counts while the keymap is off (no key is bound then). The check also skips a library binding with `NoAction` (it swallows the key and does not run next to the app) and the `Tab` and `Shift+Tab` of `Root` (the app unbinds them). `library_key` builds the key through `normalized`, so there is one normal form. The default keys would give a line at every start for `up`, `down`, `enter`, and `tab`, and the user cannot act on it. The three new default keys have no library clash (see Context).

The check compares the normal form of the app (`ctrl-shift-d`: the modifiers `ctrl`, `alt`, `shift` in this order, then the key) with the same form of a library binding. A library binding with more than one keystroke, or with the `platform` or `function` modifier, cannot equal a key of the table and is skipped.

The result is a warning in `app.log`, and the app binds the key anyway. The reason: the library context may be in the focus path of the region or may not. For example, the right-click menu belongs to the list that opened it, and `enter` there may confirm the menu or check out the branch. The app cannot tell from the binding alone, and a refusal could remove a key that works. If a user loses a key to this, a later change can refuse it (principle: laziness-protocol).

The pure part is `library_clashes(keymap, library_keys)`, where a library key is a context name and a normal-form key. The part that reads gpui is a small function that turns a `KeyBinding` into that pair. The first is tested without `App`. The second is tested with `Keystroke::parse`.

### D2. Windows and desktop keys are text in the README, not code

The app never receives `Alt+F4`, `Ctrl+Alt+Delete`, `Alt+Tab`, `Win+...`, and similar keys, or it receives them after Windows has acted. The app cannot read these from gpui, and a fixed list in the code would be a second table that nobody checks. The README names them and says that a key of the table with the same chord may never reach the app. Not checked by running: which of these keys gpui receives on this machine.

### Results of the hand check (debug exe, `rd-repo`, 2026-12-04)

- `keymap.txt` with `branch.rename = escape`: `app.log` has one line that names `branch.rename`, `escape`, and 15 library contexts (`Dialog`, `Popover`, `PopoverContent`, `Sheet`, `Combobox`, `ColorPicker`, `Select`, `Input`, `GridLayout`, `DatePicker`, `List`, `Command`, `AppMenuBar`, `PopupMenu`, `DataTable`). The first version wrote one line per context (15 lines); a test now asks for one line per key.
- Right-click menu of a branch row open: `Down` did not move the selection of the list (the menu keeps `Down`), and `Delete` opened the delete question of the list behind the menu while the menu stayed open. So the menu is in the focus path of the list: a key that the menu does not bind reaches the list. This was also true before the keymap. It is not changed here, and the README says it.
- Not checked: `Enter` and `Escape` in the open menu (the menu binds both, so the menu wins by depth); which of the 15 contexts are in a focus path of the app.

## Risks

- A library context that is in the focus path of a region of the app wins over the app by depth (gpui `keymap.rs`). The warning names the context so that the user can see it. The hand check (task 3.1) found that the right-click menu is such a case (see its results above).
- A later version of the libraries can add a binding. The check reads the bindings at start, so it follows the version without a change of the code.
