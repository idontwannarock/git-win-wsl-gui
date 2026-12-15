## 1. Code

- [x] 1.1 `GraphState::start_action` in `graph.rs`.
- [x] 1.2 Use it in `working.rs` (commit, stage family), `branches.rs` (checkout, create, rename, delete, remote delete); `sync.rs` calls it before it sets "Running".

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: mark 8.27 and roadmap item 2 (first part) done.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate remote-result-clears`.
- [x] 3.2 Hand check with real keys: after a `Fetch` the line shows "Fetched"; stage a file with `Space`; the line is empty.
