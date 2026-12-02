## 1. Slice: layout (app)

- [x] 1.1 `crates/app/src/repo_view.rs`: the result line moves below the main area. `crates/app/src/sync.rs`: `sync_note_line` always returns the element, with `min_h` of `NOTE_LINE_HEIGHT` (20 px) and `max_h` of `NOTE_MAX_HEIGHT` (120 px). No unit test (design D4).
- [x] 1.2 Check by hand in the debug exe on a temporary repository. First try (the line only moved to the bottom, shown only with a note): the "Unstaged" header moved from y=425 to y=413 after `Fetch`. After the fix (design D2): the pixel compare of the screenshots before and after `Fetch` differs only in the rows y=87 to 118 (the button state) and y=804 to 813 (the text "Fetched"). With the remote URL set to a missing path, `Fetch` shows the 5-line Git error in red at the bottom, whole and readable; the main area got shorter. Not checked by hand: `Pull` and `Push` (same code path), the History tab, a WSL repository, and an error longer than 120 px.

## 2. Slice: documents and final checks (blocked by 1)

- [x] 2.1 `openspec/follow-ups.md`: 8.26 done. `README.md`: one line under Remote about the result line.
- [x] 2.2 Run `cargo test` (empty `GIT_CONFIG_GLOBAL`), `cargo clippy -- -D warnings`, `cargo build --release`, `openspec validate --specs`. Result: 153 app tests and 312 gitcore tests passed, clippy was clean, the release build passed with `--locked`.
