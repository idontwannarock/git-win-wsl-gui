## 1. Code

- [x] 1.1 gitcore: `Cancel`, `run_cancellable`, `CommandError::Cancelled`; `fetch`, `pull`, `push_upstream`, `push_to` take `&Cancel`; tests (a stalled fetch, push and pull, a cancel after the end, a WSL repository).
- [x] 1.2 app: `RunningRemote`, `cancel_remote`, the `Cancel` button, `SyncNote::Cancelled`, `settle` test.

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: 8.23 done; roadmap item 4 done.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate cancel-remote-command`.
- [x] 3.2 Hand check on the release build: with a remote that does not answer, `Fetch` shows `Cancel`; `Cancel` ends it, the result line shows `Cancelled`, the buttons work again; closing a tab with a running Fetch ends the Git process.
- [x] 3.3 Not covered by an automated test: the tab-close scenario (the unit test covers the drop of `RunningRemote`, the hand check covers the tab) and the kill of the helper process in WSL (the WSL test asserts `Cancelled` and a time bound; a `git remote-ext` process was checked by hand in a scratch run).
