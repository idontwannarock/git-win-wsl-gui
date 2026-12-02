## 1. Slice: the command (gitcore)

- [x] 1.1 (tdd) `crates/gitcore/src/status.rs`: `WorkingFile::is_untracked`. `crates/gitcore/src/index.rs`: `remove_untracked(location, files)`; `run_on_paths` takes the command as a slice. Tests: it removes every untracked file, also in a sub folder and with a space, a non-ASCII name, a leading dash, or brackets; it keeps a modified tracked file, a staged new file, and an ignored file; an empty list and a list without untracked files do nothing. No new WSL test: the path rule is the same as in `discard`, which has one (`discards_a_modified_and_an_untracked_file_in_a_wsl_repository`).

## 2. Slice: prompt and menu (app, blocked by 1)

- [x] 2.1 (tdd) `crates/app/src/working.rs`: `DiscardTarget::Untracked`, `DiscardPrompt::ask_untracked`, `keep_if_discardable` for it, `discard_question` ("Remove N untracked files?", singular for 1), `discard_confirm_label` (`Remove` for this target). Tests: asked only when an untracked file exists; the question ends when none is left; the count counts only untracked files; the newest question replaces the older one; the button label.
- [x] 2.2 The menu item `Remove all untracked files` in the Unstaged header menu (`unstaged_header_menu` replaces `discard_all_menu`), grey while busy and when no untracked file exists; `confirm_discard` runs `remove_untracked`.
- [x] 2.3 Check by hand in the debug exe on a temporary repository (3 untracked files, one in a sub folder, a modified tracked file, an ignored file). Result: the menu shows both items; the question reads "Remove 3 untracked files?"; `Cancel` kept every file; the first run showed the confirm button as `Discard` (found by hand, fixed with `discard_confirm_label`, spec scenario added); after the fix the button reads `Remove`; confirming deleted the 3 files, kept `a.txt` (modified) and the ignored `keep.log`, left the empty `sub` folder, and the item went grey. Not checked by hand: the busy state, a nested Git repository in the app (the command was checked in a shell, see 4.1), and a WSL repository.

## 3. Slice: documents and final checks (blocked by 2)

- [x] 3.1 `README.md`: the Changes section. `openspec/follow-ups.md`: 8.31 done.
- [x] 3.2 Run `cargo test` (empty `GIT_CONFIG_GLOBAL`), `cargo clippy -- -D warnings`, `cargo build --release`, `openspec validate --specs`. Result: 152 app tests and 311 gitcore tests passed (empty `GIT_CONFIG_GLOBAL`), clippy was clean, the release build passed with `--locked`, 9 specs valid.

## 4. Review fixes

- [x] 4.1 Correctness lens: `git clean -f` skips a folder that holds another Git repository without an error (verified in a shell: exit 0, the folder stays). The spec said "when Git refuses, show the git error", and the README and design D1 said so too. Fixed: `WorkingFile::is_removable_untracked` (untracked and the path does not end in `/`) feeds `remove_untracked` and the count; spec, README, and design D1 now say the folder stays and is not counted. New tests: one in gitcore (a nested repository stays) and one in app (not counted). Result after the fix: 153 app tests passed, the 3 `removing_untracked` tests of gitcore passed, clippy clean.
- [x] 4.2 Design lens: `discard_confirm_label` used a wildcard arm; it now lists every `DiscardTarget` variant, so a new variant fails to compile until it gets a label.
- Not changed (noted by the design lens, outside this change): `discard` could call `run_on_paths`; `DiscardTarget::File` of an untracked file still says "Discard" although it deletes the file; the pairs `ask_all` and `ask_untracked` stay until a third target appears.
- Lenses not run: failure-handling, tests, security, comments, conventions.
