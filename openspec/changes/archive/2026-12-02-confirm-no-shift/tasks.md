## 1. Slice: layout (app)

- [x] 1.1 `crates/app/src/working.rs`: move the discard question into the `flex_1` container of the Unstaged list (design D1). No unit test (design D2).
- [x] 1.2 Check by hand in the debug exe on a temporary repository (3 unstaged files): before and after `Discard all changes` the "Unstaged" header stays at y=425 and the rows at y=457, 479, 501 in the window shot; the question shows at the bottom, above the commit box. The branch panel (select `topic`, press `Delete`): its rows stay and only the list gets shorter. Result: checked by hand, nothing moved. Not checked by hand: a list longer than the area (rows scroll under the question) and the question of a hunk or of lines.

## 2. Slice: documents and final checks (blocked by 1)

- [x] 2.1 `openspec/follow-ups.md`: 8.34 done. No README change (no user-facing text changes).
- [x] 2.2 Run `cargo test` (empty `GIT_CONFIG_GLOBAL`), `cargo clippy -- -D warnings`, `cargo build --release`, `openspec validate --specs`. Result: 153 app tests and 312 gitcore tests passed, clippy was clean, the release build passed with `--locked`.
