## 1. Slice: cut a patch to the selected lines (gitcore, pure)

- [x] 1.1 (tdd) `crates/gitcore/src/hunk.rs`: `LineSpan` and `lines_patch(patch, span) -> Option<String>`. Tests: one added line of three; one removed line; a span on the new side skips removed lines in between; a span that ends on the other side takes the lines between in patch order, in either direction; a span across two hunks; a hunk with no selected change line is left out; context lines only gives `None`; an end that matches no line gives `None`; new counts and new starts of the header (including a count of 0); the `old mode` and `new mode` lines are dropped; a `\ No newline` marker goes with its dropped line; CRLF bytes stay.

## 2. Slice: discard (gitcore, blocked by 1)

- [x] 2.1 Rename `discard_hunk` to `discard_patch`.
- [x] 2.2 (tdd) Tests on a temporary repository: discard one added line of a hunk of three; bring back one removed line; discard lines across two hunks; the staged part stays; a CRLF file works; a file changed after the patch was made gives a git error and no change; a path with spaces and non-ASCII characters works.

## 3. Slice: prompt state (blocked by 2)

- [x] 3.1 (tdd) `DiscardTarget::Lines { path, patch }`. Tests: ask lines; the question ends when the file can no longer be discarded; the question text names the file.

## 4. Slice: UI (blocked by 3)

- [x] 4.1 `DiscardTarget::Lines` from the selection of the diff state (`DiffSide` to `PatchSide`), the item `Discard selected lines` in the right-click menu, the confirmation text, and the confirm path.
- [x] 4.2 Check by hand in the debug exe on a temp repository: select with the mouse on the line numbers and with `Shift` and the arrow keys; the right-click keeps the selection; the item is enabled and disabled; `Cancel`; `Discard` of one added line, one removed line, and a selection across two hunks; a staged diff and an untracked file (item disabled); a file changed after the selection (git error, no change). Result: checked by hand: a click on one line number selects that line; the right-click keeps the selection and enables the item; the item is grey with no selection; `Cancel` leaves the file unchanged; `Discard` of one added line of three removed only that line; a drag from a removed line (`line15`) across a hunk header to an added line (`TWENTYFIVE`) restored `line15` and reverted the `line25` pair in the second hunk, and kept `line14`, `x`, and `z`. Not checked by hand: `Shift` with the arrow keys, a removed line alone, a staged diff, an untracked file (same check as `Discard this hunk`: the selected file must be unstaged and restorable), a file changed after the selection (covered by the gitcore test).

## 5. Slice: documents and final checks (blocked by 4)

- [x] 4.3 Review fixes: a kept removed line loses its `\ No newline` marker when an unselected added line follows (design D5; a real-git test showed `lastLAST` before the fix); `DiscardTarget::Hunk` and `Lines` became `Patch { part, .. }` (D7); `cut_hunk` split out of `lines_patch`; `selected_lines_under_pointer` became `selected_lines_patch`. Declined: folding the marker into `BodyLine` (the marker rule is now two lines in `cut_hunk`, and a second line kind would cost more than it saves).
- [x] 5.1 `README.md` Changes note. `openspec/follow-ups.md`: 8.31 keeps only the bulk removal of untracked files.
- [x] 5.2 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo build --release`, and the tests with an empty `GIT_CONFIG_GLOBAL`. Result: 106 app tests and 274 gitcore tests passed (empty `GIT_CONFIG_GLOBAL`; the hunk tests also passed with `GIT_CONFIG_NOSYSTEM=1`), clippy was clean, the release build passed, `openspec validate` passed.
