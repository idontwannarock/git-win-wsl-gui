## 1. Slice: warning (app)

- [x] 1.1 Red: 4 tests for `head_is_pushed` in `crates/app/src/working.rs` (upstream and 0 ahead: true; ahead: false; no upstream or no counts: false; no branch or no commit: false). Result: `cargo test -p app head_is_pushed` failed with `cannot find function head_is_pushed`.
- [x] 1.2 Green: `head_is_pushed(Option<&Branch>) -> bool`, `Working::amends_a_pushed_commit`, and the warning line in the commit box (`PUSHED_AMEND_WARNING`, warning color, `text_xs`). Result: 157 app tests passed.
- [x] 1.3 Check by hand in the debug exe on a temporary repository with a remote. Amend on with a pushed head: the warning shows. The first text ("This commit is already pushed. After the amend, Push is refused.") wrapped to two lines in the 320 px commit box, so the text is now shorter and fits one line. Amend off: no warning. After a local commit (`Push ↑1`) with amend on: no warning. Not checked by hand: a branch without upstream, a gone upstream, a push that clears the warning, WSL.

## 2. Slice: documents and final checks (blocked by 1)

- [x] 2.1 `README.md`: the Amend bullet describes the warning. `openspec/follow-ups.md`: 8.33 done.
- [x] 2.2 Run `cargo test` (empty `GIT_CONFIG_GLOBAL`), `cargo clippy -- -D warnings`, `cargo build --release`, `openspec validate --specs`. Result: 157 app tests and 312 gitcore tests passed, clippy was clean, the release build passed with `--locked` (before the review fixes in section 3).

## 3. Review fixes

- [x] 3.1 Design lens: `head_is_pushed` tested `oid`, `upstream`, and the counts, but Git prints the counts only with a commit and an upstream. Fixed: it tests the counts alone, and the two tests of impossible states are gone (3 tests left).
- [x] 3.2 Correctness lens: an upstream that is a local branch gives counts, so the warning shows for a commit that no remote holds. Not fixed: it needs one more Git call per status refresh, the setup is rare, and the warning blocks nothing. Written in the design under Risks.
- [x] 3.3 Design lens: the warning line moves the lists by one line when amend turns on. Accepted (design D3). Noted under 8.34 in `openspec/follow-ups.md`.
- Lenses not run: failure-handling, tests, security, comments, conventions.
