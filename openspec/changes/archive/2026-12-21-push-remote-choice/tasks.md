## 1. Code

- [x] 1.1 gitcore: `plan_push`, `push_upstream`, `push_to`, tests on real repositories (upstream, one remote, two remotes with `origin` first, no remote, push to a chosen remote sets the upstream).
- [x] 1.2 app: `SyncOutcome`, `settle` (with a test), `run_remote`, `push_to_remote`, `cancel_push_choice`, `push_choice`, the choice line.

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: 8.24 done.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate push-remote-choice`.
- [x] 3.2 Hand check on the release build: a branch without an upstream in a repository with two remotes shows `Push to:` with `origin` first; `Cancel` closes it; a button pushes and sets the upstream.
