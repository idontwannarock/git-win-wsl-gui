## 1. Code

- [x] 1.1 gitcore: `merge` with tests on real repositories (a branch that is ahead, the merge commit and its message, a remote branch, a tag of the same name, nothing to do, a conflict, older conflicts, a hook that refuses, another current branch, a file that would be overwritten).
- [x] 1.2 app: the menu item, the question with the check box, the action, the row `branch.merge`; tests for when the question opens, closes, and stays.

## 2. Docs

- [x] 2.1 `README.md`: merge, the key, the stopped operation. `openspec/follow-ups.md`: roadmap item 6 done.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate merge-branch`.
- [x] 3.2 Hand check on the release build: the menu item and its grey state; a merge with the box off and with the box on; a merge with nothing to do; a merge with a conflict opens the Changes tab with the line.
