## 1. Slice: the menu rule (app, pure)

- [x] 1.1 (tdd) `crates/app/src/working.rs`: `FileAction { Stage, Unstage, Discard }` and `file_actions(side, file, busy) -> Vec<(FileAction, bool)>`. Tests: a staged file gives `Unstage` only; an unstaged file gives `Stage` and `Discard`; while busy every item is off; `Discard` is off for a conflicted file, for a file added with `git add -N`, and for a renamed or copied file (`can_discard` false), and on for a modified, a deleted, and an untracked file.

## 2. Slice: menu, key, button (app, blocked by 1)

- [x] 2.1 The row menu on the file rows (`Stage`, `Unstage`, `Discard` from `file_actions`): each item selects the row and then calls `toggle_selected` or `ask_discard`. The key `Delete` on the Unstaged list calls `ask_discard`, which gets the busy guard. Remove the `Discard` button and `can_discard_selected` if nothing else uses it.
- [x] 2.2 Check by hand in the debug exe on a temporary repository: right-click an unstaged file (also one that is not selected): `Stage` and `Discard`; right-click a staged file: `Unstage`; a row of the Staged list has only `Unstage`; `Discard` grey for a file added with `git add -N`; `Delete` key opens the question; `Cancel`; `Space` still works; the Discard button is gone; the header menu and the diff menu still work. Result: checked by hand: the Discard button is gone; right-click on an unstaged file that was not selected showed `Stage` and `Discard`; `Stage` moved `c.txt` to the staged list and the selection moved on; right-click on a staged file showed `Unstage`, and `Unstage` moved it back; `Discard` on `a.txt` showed "Discard changes to a.txt?" and `Cancel` kept the file; the `Delete` key on the focused Unstaged list showed the same question; `Space` still staged the selected file. Found while checking: the confirmation still moves the lists when it shows (follow-up 8.34), so a click made right after `Cancel` can hit another row. Not checked by hand: `Discard` grey for a conflicted file and for a file added with `git add -N` (the rule has unit tests), the busy state, the header menu and the diff menu (their code did not change).

## 3. Slice: documents and final checks (blocked by 2)

- [x] 3.1 `README.md`: the Changes section (`Discard`) and the key table (`Delete` on the Unstaged list; a line for the menu of the file rows). `openspec/follow-ups.md`: 8.35 done.
- [x] 3.2 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo build --release`, and the tests with an empty `GIT_CONFIG_GLOBAL`; `openspec validate --specs`. Result: 147 app tests and 309 gitcore tests passed (empty `GIT_CONFIG_GLOBAL`), clippy was clean, the release build passed.

## 4. Review fixes

- [x] 4.1 Design lens: the spec scenario "Not discardable" said that `Discard` is grey on a staged file, but a row of the Staged list has only `Unstage` (the rule, the test `a_staged_row_offers_unstage_only`, and the README say so). Fixed in the spec, the proposal, and task 2.2: a conflicted file gives a grey item, a staged file gives a menu with only `Unstage`, and the key `Delete` does nothing with a staged file, a conflicted file, or no selection.
- Correctness lens: nothing found. Lenses not run: failure-handling, tests, security, comments, conventions.
