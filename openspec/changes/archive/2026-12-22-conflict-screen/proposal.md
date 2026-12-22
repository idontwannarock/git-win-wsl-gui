## Why

A merge, rebase, cherry-pick, or revert that stops on a conflict leaves the app with no sign of it: the files show `!`, the diff of a conflicted file fails with a parser error (follow-ups 8.10), and the only way out is a terminal. The next roadmap items (merge, rebase, cherry-pick, revert) all end in this state.

## What Changes

- The Changes tab detects a merge, rebase, cherry-pick, or revert that is stopped. A line above the lists shows `Merging · 2 conflicts` (or the matching word), with `Abort` and `Continue`.
- `Abort` asks in the same line first, then runs `git <operation> --abort`.
- `Continue` runs `git <operation> --continue` without an editor, and is disabled while a conflicted file is left. The commit box is not changed.
- The line has a right-click menu with the same two actions. There is no key.
- A conflicted file shows a message in place of its diff: "This file has conflicts. Edit it in an editor, then stage it to mark it resolved."

## Capabilities

### Modified Capabilities
- `working-tree`: requirements "A stopped operation is shown with Abort and Continue" and "A conflicted file shows a message in place of its diff".

## Impact

- `crates/gitcore/src/operation.rs`: `Operation`, `in_progress`, `abort`, `continue_operation`.
- `crates/gitcore/src/exec.rs`, `runner.rs`: `command_with_env`, `into_result`, `open_git_path`; `remote.rs` and `index.rs` use the first two in place of their own copies.
- `crates/app/src/operation.rs`: the line, the abort question, the menu, the actions.
- `crates/app/src/working.rs`: `Working.stopped`, the status task reads the operation, `run_action`, the message for a conflicted file.
- `openspec/follow-ups.md`: roadmap item 5 and 8.10 done.