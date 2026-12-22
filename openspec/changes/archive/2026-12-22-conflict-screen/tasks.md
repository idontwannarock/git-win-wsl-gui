## 1. Code

- [x] 1.1 gitcore: `Operation`, `in_progress`, `abort`, `continue_operation` with tests on real repositories (each kind, abort, continue, a second stop, a partly done sequence, a failed `--exec`, a merge inside a rebase, refs named like state files, a linked worktree, a WSL repository).
- [x] 1.2 app: the status task reads the operation; the line with the count, `Abort`, `Continue`, the abort question, the menu; tests for the text, for when `Continue` is on, and for when the question stays.
- [x] 1.3 app: the message for a conflicted file; a test for `diff_unavailable`.

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: roadmap item 5 and 8.10 done.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate conflict-screen`.
- [x] 3.2 Hand check on the release build: in a repository with a stopped merge, the Changes tab shows the line and the count; a conflicted file shows the message; `Continue` is disabled until the file is staged, then it makes the merge commit; `Abort` asks first, then restores; the right-click menu shows both actions; a rebase that stops twice shows the new count and no error.
- [x] 3.3 Not covered by an automated test: the buttons, the menu, and the abort question as drawn on screen (the hand check covers them).