## 1. Slice: warning (app)

- [x] 1.1 Red: 4 tests for `head_is_pushed` in `crates/app/src/working.rs` (upstream and 0 ahead: true; ahead: false; no upstream or no counts: false; no branch or no commit: false). Result: `cargo test -p app head_is_pushed` failed with `cannot find function head_is_pushed`.
- [x] 1.2 Green: `head_is_pushed(Option<&Branch>) -> bool`, `Working::amends_a_pushed_commit`, and the warning line in the commit box (`PUSHED_AMEND_WARNING`, warning color, `text_xs`). Result: 157 app tests passed.
- [x] 1.3 Check by hand in the debug exe on a temporary repository with a remote. Amend on with a pushed head: the warning shows. The first text ("This commit is already pushed. After the amend, Push is refused.") wrapped to two lines in the 320 px commit box, so the text is now shorter and fits one line. Amend off: no warning. After a local commit (`Push ↑1`) with amend on: no warning. Not checked by hand: a branch without upstream, a gone upstream, a push that clears the warning, WSL.

## 2. Slice: documents and final checks (blocked by 1)

- [x] 2.1 `README.md`: the Amend bullet describes the warning. `openspec/follow-ups.md`: 8.33 done.
- [x] 2.2 Run `cargo test` (empty `GIT_CONFIG_GLOBAL`), `cargo clippy -- -D warnings`, `cargo build --release`, `openspec validate --specs`. Result: 157 app tests and 312 gitcore tests passed, clippy was clean, the release build passed with `--locked`.
