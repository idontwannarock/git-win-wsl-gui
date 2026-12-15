## 1. Code

- [x] 1.1 Tests: `label_when_due` (a fast command shows nothing; 100 ms or more shows the label), the remote texts.
- [x] 1.2 `Working` label and start time, `finish_action`, `busy_label`; `RepoView::start_action` with the redraw timer; labels at the 8 call sites; the result line shows the busy text.

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: 8.2 done; roadmap item 3 first part.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate busy-states`.
- [x] 3.2 Hand check with real keys: a `pre-commit` hook that sleeps 2 s; commit shows "Committing..." after about 100 ms and clears at the end; `Space` on a file shows no text.