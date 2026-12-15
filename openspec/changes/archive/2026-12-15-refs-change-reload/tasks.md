## 1. Code

- [x] 1.1 Test in `refs.rs`: the grouped refs stay equal until a branch is added or removed, HEAD moves, or a branch moves.
- [x] 1.2 `GraphState.refs_task`, `check_refs`, `finish_refs_check`; `reload_history` keeps its task there; callers in `activate` and `poll_working`.

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: 8.5 done; roadmap item 3 done.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate refs-change-reload`.
- [x] 3.2 Hand check on the release build: with a repository open, run `git branch outside` in a terminal; the branch list shows `outside` within about 3 s; `git branch -D outside` removes it.
