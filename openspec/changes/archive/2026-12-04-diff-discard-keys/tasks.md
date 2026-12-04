## 1. Slice: the keys

- [x] 1.1 Red (`cannot find function hunk_patch_at`) then green: pure `hunk_patch_at(patch_text, side, line)` in `working.rs`, shared by the hover and the selection. Tests: a line of the second hunk gives the patch of the second hunk only (both sides); a line outside every hunk gives `None`.
- [x] 1.2 Red (`no variant DiffView`, then the README test failed with 2 rows missing) then green: region `DiffView`, actions `DiffDiscardHunk` and `DiffDiscardLines`, rows `diff.discard_hunk` = `ctrl-shift-h` and `diff.discard_lines` = `ctrl-shift-l` in `keymap.rs`. The test of the default keys and the region test cover the rows. 195 app tests passed, clippy clean.
- [x] 1.3 `working.rs`: the wrapper of the diff has `key_context(DiffView)` and two handlers (`ask_discard_selected_hunk`, `ask_discard_selected_lines`). The busy limit and the restorable limit come from `selected_range` and `selected_restorable`. No unit test calls the handlers (they need an `App`); the hand check covers them.
- [x] 1.4 README Keyboard table: the two rows, the region `DiffView`, and the explanation of the selection.

## 2. Slice: check and close

- [x] 2.1 Result in design, "Results of the hand check". By hand (debug exe, a repo with an unstaged file that has two hunks): select a line in the second hunk, press the keys (remapped to `F4` and `F5` in `keymap.txt` because the hand-check tool cannot press a modifier); check the questions and that the other hunk stays.
- [x] 2.2 Results: 195 app tests and 312 gitcore tests passed; clippy clean; `cargo build --release` finished; the change validates. `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate --specs`, follow-up 8.39 done, archive.
