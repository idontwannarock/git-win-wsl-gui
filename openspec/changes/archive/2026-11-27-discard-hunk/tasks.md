## 1. Slice: hunk text (gitcore, pure)

- [x] 1.1 (tdd) `crates/gitcore/src/hunk.rs`: `hunk_at(patch, side, line)` and `hunk_patch(patch, index)`. Tests: a line of each side finds its hunk; a line between two hunks finds none; a zero-count hunk (pure add, pure delete) matches only on its non-empty side; a patch with no hunk (binary, mode only) finds none; `hunk_patch` returns the header plus only that hunk, with the "no newline at end of file" marker kept.

## 2. Slice: discard (gitcore, blocked by 1)

- [x] 2.1 `run_with_input` in `crates/gitcore/src/exec.rs`.
- [x] 2.2 (tdd) `discard_hunk(location, patch, index)`. Tests on a temporary repository: reverses only that hunk; the staged part stays; the only hunk of a file brings back the index content; a deleted file comes back; a CRLF file works with the system `core.autocrlf`; a file changed after the patch was made gives a git error and no change; a path with spaces and non-ASCII characters works.

## 3. Slice: prompt state (blocked by 2)

- [x] 3.1 (tdd) `DiscardTarget::Hunk { path, patch, index }`. Tests: ask hunk; the question ends when the file can no longer be discarded; the newest question replaces the older one; the question text names the file.

## 4. Slice: UI (blocked by 3)

- [x] 4.1 The diff of an unstaged file stores the hovered line (`on_line_hover`), sits in a `div` with a right-click menu `Discard this hunk`, and the confirmation runs `discard_hunk`.
- [x] 4.4 Review fixes: `discard_hunk` takes the one-hunk patch (no index), `hunk_patch` drops `old mode` and `new mode` lines, `HoverTracker` replaces the plain hovered field (design D8), and `finish_working_patch` resets it. Checked by hand: the item stays enabled after the pointer moves down or up between lines, and is grey on a hunk header.
- [x] 4.3 A failed index action keeps its error (`Working.action_error`, design D7). Found in the hand check of 4.2: a refused hunk discard showed no error, and neither did a failed `Stage all`.
- [x] 4.2 Check by hand in the debug exe on a temp repository: hover side of an added line, a removed line, and a context line; the menu item enabled and disabled; `Cancel`; `Discard` with two hunks (only one goes); a staged diff (item disabled); an untracked file (item disabled); a changed file after the diff was drawn (git error, no change). Result: checked by hand: a removed line (hunk found on the old side), an added line, the hunk header (item grey), an untracked file (item grey), two hunks (only the chosen one went), a file changed after the question (git error shown, file unchanged). Not checked by hand: a context line, `Cancel`, a staged diff (same check as the untracked file: the selected file must be unstaged and restorable).

## 5. Slice: documents and final checks (blocked by 4)

- [x] 5.1 `README.md` Changes note. `openspec/follow-ups.md`: 8.31 keeps "discard lines".
- [x] 5.2 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo build --release`, and the tests with an empty `GIT_CONFIG_GLOBAL`. Result: 98 app tests and 249 gitcore tests passed (empty `GIT_CONFIG_GLOBAL`; the hunk tests also passed with `GIT_CONFIG_NOSYSTEM=1`), clippy was clean, the release build passed, `openspec validate` passed.
