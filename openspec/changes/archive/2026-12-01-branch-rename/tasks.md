## 1. Slice: the Git call (gitcore)

- [x] 1.1 (tdd) `crates/gitcore/src/branch.rs`: `rename(location, from, to)` runs `branch -m -- from to`. Tests: a branch that is not current; the current branch (HEAD follows); the upstream and the remote branch stay; a name that exists gives the Git error and changes nothing; `a b` and `-x` give the Git error; the old name `-x` of an existing branch is read as a name; the same name succeeds; a missing old branch gives the Git error; inside WSL (the test returns when no WSL distro is there, like the other WSL tests).

## 2. Slice: rename state (app, pure)

- [x] 2.1 (tdd) `crates/app/src/branches.rs`: `BranchPanel.renaming: Option<String>`; `ask_rename(name)` for a local branch only; `cancel_rename`; opening one prompt closes the other; `select_branch` of another branch closes it; `show_refs` closes it when the branch is gone and keeps it when the branch stays. Tests for each.

## 3. Slice: UI and flow (blocked by 1, 2)

- [x] 3.1 The menu item `Rename` on local rows, the box (title, input with the old name, `Rename`, `Cancel`), the input made lazily, Enter in the input confirms; `confirm_rename` trims, ignores an empty name and a busy panel, runs `rename` in the background, closes the box on success and keeps it with the error on failure; reload after success.
- [x] 3.2 Check by hand in the debug exe on a temporary repository: rename a non-current branch; rename the current branch; a name that exists (error, box stays, text stays); `a b`; empty (button disabled); `Cancel`; selecting another branch closes the box; the delete box and the rename box exclude each other; a branch with an upstream keeps `origin/<old>` and the delete box then shows the bold name. Result: checked by hand: `solo` renamed to `solo2` with `Enter`; the current branch `main` renamed to `trunk` (HEAD followed, the mark moved); `solo` to `main` showed "a branch named 'main' already exists", the box and the text stayed; `a b` showed "not a valid branch name", the box stayed; an empty input disabled `Rename`; selecting another branch closed the box; opening the rename box closed the delete box; `topic` (upstream `origin/topic`) renamed to `topic3` kept `origin/topic` and the upstream, and its delete box showed the bold `origin/topic` and "Its name is not topic3."; the right-click menu of a remote row had only `Create branch here`. Not checked by hand: the `Cancel` button (the state change is tested).

## 4. Slice: documents and final checks (blocked by 3)

- [x] 4.1 `README.md` Branches section: rename, and the note that the remote branch and the upstream stay. `openspec/follow-ups.md`: 8.30 done.
- [x] 4.2 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo build --release`, and the tests with an empty `GIT_CONFIG_GLOBAL`; `openspec validate --specs`. Result: 138 app tests and 309 gitcore tests passed (empty `GIT_CONFIG_GLOBAL`), clippy was clean, the release build passed.

## 5. Review fixes

- [x] 5.1 Correctness lens: a rename that ended closed the box of another branch that the user had opened meanwhile. Fix: `end_rename(from)` closes the box only when it is still the box of the renamed branch (`finish_rename` gets the old name). Test: `a_finished_rename_closes_only_its_own_box`.
- [x] 5.2 Design lens: `ask_rename` returns whether the box opened, and `start_rename` no longer reads `renaming()` again. Test: `asking_to_rename_says_whether_the_box_opened`.
- [x] 5.3 Declined (design lens): merge `confirming_delete` and `renaming` into one `enum Prompt`. The two boxes exclude each other in `select`, `ask_delete`, and `ask_rename`, a test pins it, and no path breaks it today. The merge changes about 20 tests of the delete prompt for no change of behavior (laziness-protocol). Reopen it if a third box comes.
- Lenses not run: failure-handling, tests, security, comments, conventions. Result after the fixes: 140 app tests passed, clippy clean.
