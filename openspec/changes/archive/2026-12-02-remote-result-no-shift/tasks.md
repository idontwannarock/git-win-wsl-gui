## 1. Slice: layout (app)

- [x] 1.1 `crates/app/src/repo_view.rs`: the result line moves below the main area. `crates/app/src/sync.rs`: `sync_note_line` always returns the element, shows `EMPTY_NOTE` (a no-break space) when there is no note, and has `max_h` of `NOTE_MAX_HEIGHT` (120 px). No unit test (design D4).
- [x] 1.2 Check by hand in the debug exe on a temporary repository. First try (the line only moved to the bottom, shown only with a note): the "Unstaged" header moved from y=425 to y=413 after `Fetch`. After the fix (design D2): the pixel compare of the screenshots before and after `Fetch` differs only in the rows y=87 to 118 (the button state) and y=804 to 813 (the text "Fetched"). With the remote URL set to a missing path, `Fetch` shows the 5-line Git error in red at the bottom, whole and readable; the main area got shorter. Not checked by hand: `Pull` and `Push` (same code path), the History tab, a WSL repository, and an error longer than 120 px.

## 2. Slice: documents and final checks (blocked by 1)

- [x] 2.1 `openspec/follow-ups.md`: 8.26 done. `README.md`: one line under Remote about the result line.
- [x] 2.2 Run `cargo test` (empty `GIT_CONFIG_GLOBAL`), `cargo clippy -- -D warnings`, `cargo build --release`, `openspec validate --specs`. Result: 153 app tests and 312 gitcore tests passed, clippy was clean, the release build passed with `--locked`.

## 3. Review fixes

- [x] 3.1 Design lens: the fixed `NOTE_LINE_HEIGHT` of 20 px had only about 0.6 px of margin above the line height of `text_xs`, and a font change would break the rule without a test. Fixed: the empty note shows a no-break space (`EMPTY_NOTE`), so the font sets the height; the constant and the `min_h` are gone. By hand after the fix: the pixel compare of the screenshots before and after `Fetch` differs only in the rows y=87 to 118 (button state), y=805 to 814 (the text), and one anti-aliasing pixel in the tab bar (x=100, y=59). Nothing differs between y=119 and y=804.
- [x] 3.2 Design lens: the cost in design D2 was 20 px; it is the line plus the 4 px gap, so about 24 px. Fixed in the design.
- [x] 3.3 Design lens: `openspec archive` removed two blank lines in `openspec/specs/remote-sync/spec.md` and added one at the end. Restored by hand (same quirk as in `ui-theme`).
- Correctness lens: nothing found. Lenses not run: failure-handling, tests, security, comments, conventions.
