## 1. Code

- [x] 1.1 Tests: in `refs.rs` the grouped refs stay equal until a branch or a tag is added or removed, HEAD moves, or a branch moves; in `repo_view.rs` `refs_changed` (equal, different, failed listing).
- [x] 1.2 `GraphState.refs_task`, `check_refs`, `finish_refs_check`, `refresh_all`; `reload_history` keeps its task there; callers in `activate` and `poll_working`.

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: 8.5 done; roadmap item 3 done.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate refs-change-reload`.
- [x] 3.2 Hand check on the release build: with a repository open, run `git branch outside` in a terminal; the branch list shows `outside` within 4 s; a commit in the terminal shows in the graph within 4 s; `git branch -D outside` removes it.
