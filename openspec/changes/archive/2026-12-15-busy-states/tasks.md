## 1. Code

- [x] 1.1 Tests: `label_when_due` (a fast command shows nothing; 100 ms or more shows the label), the remote texts.
- [x] 1.2 `Working.running` (label, start time, delay, task), `finish_action`, `busy_label`; `RepoView::start_action` and `start_action_after` with the redraw timer; labels at the 13 call sites; the result line shows the busy text. Fetch, pull, and push use a zero delay, so `SyncNote` keeps only `Done` and `Failed`.

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: 8.2 done; roadmap item 3 first part.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate busy-states`.
- [x] 3.2 Hand check with real keys: a `pre-commit` hook that sleeps 8 s (set `core.hooksPath` in the test repository, because the global config redirects hooks); commit shows "Committing..." after about 100 ms and clears at the end; `Space` on a file shows no text.
