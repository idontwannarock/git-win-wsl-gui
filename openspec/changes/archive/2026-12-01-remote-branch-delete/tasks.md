## 1. Slice: upstream in the refs (gitcore)

- [x] 1.1 (tdd) `crates/gitcore/src/refs.rs`: `RefLabel.upstream`, the fifth field `%(upstream:short)`. Tests: a local branch with an upstream; an empty field gives `None`; remote branches and tags give `None`; a real repository with `branch -u`; a line with four fields is still an error.

## 2. Slice: the rule for the remote branch (gitcore, pure)

- [x] 2.1 (tdd) `crates/gitcore/src/branch.rs`: `remote_counterpart(local, upstream, remote_branches) -> Option<String>`. Tests: upstream wins; upstream that is a local branch is skipped; upstream that is not in the list is skipped; same name; several remotes and `origin` wins; several remotes and no `origin` gives `None`; a name with `/` (`origin/a/topic` is not a match for `topic`); `origin/a/topic` matches local `a/topic`; none.

## 3. Slice: the remote delete (gitcore, blocked by 2)

- [x] 3.1 (tdd) `crates/gitcore/src/remote.rs`: `delete_remote_branch(location, "<remote>/<branch>")`. Tests on a bare repository: a plain branch is gone from the remote and from the remote-tracking list; `feature/x`; a name that starts with `-`; a branch already gone on the remote succeeds and clears the stale entry; a tag with the same name stays (found with Git: the short name `topic` deleted the remote tag when the branch was gone); a remote that cannot be reached gives the Git error; a remote named `my/remote`; a name with no matching remote gives an error and runs no push.

## 4. Slice: prompt state (blocked by 1, 2)

- [x] 4.1 (tdd) `crates/app/src/branches.rs`: `DeletePrompt` as an enum (`Local`, `Remote`), `AlsoRemote`. Tests: a remote branch can be deleted, a tag cannot, the current branch cannot; a local prompt has the box with a counterpart and not without; ticking toggles only the remote box; a remote prompt has no force mode; the prompt ends when the selection changes.

## 5. Slice: UI and flow (blocked by 3, 4)

- [x] 5.1 The confirmation texts and boxes (names the remote branch; the server warning for a remote prompt). `confirm_delete`: local first, then the remote only after success; errors as in the spec; reload after each.
- [x] 5.2 Check by hand in the debug exe on a temporary repository with a bare remote: the box with an upstream, with only the same name, with none; delete both; local refused with the box on (remote stays); delete a selected remote branch; `feature/x`; a remote that is gone (error text); Cancel. Result: checked by hand: local `topic` (upstream `origin/topic`) showed "Also delete the remote branch origin/topic", off; ticked and confirmed, both the local and the server branch were gone and the list updated; `ahead` (a local-only commit) with the box ticked and `Force` off was refused (the error text showed, the server branch stayed, the prompt came back with both boxes off), and with both boxes ticked both were deleted; `samename` (no upstream) named `origin/samename`; `solo` had no remote box; `Cancel` deleted nothing; the selected remote branch `origin/feature/x` showed "Delete the remote branch origin/feature/x?" with the server warning and no force box, and the confirm removed it from the server; `origin/gone-soon`, already deleted on the server behind the app, was removed from the list without an error; with the remote unreachable, a ticked delete removed the local branch, kept `origin/samename`, and showed the Git error. Found while checking: `git branch -d` counts a branch as merged when its commits are in its upstream, so `wip` (pushed) was deleted with `Force` off. That is Git's rule, not a defect.

- [x] 5.3 Review fixes (design lens): `start_remote_delete` and `finish_remote_delete` lost the `local_deleted` flag; a remote delete always reloads the list and then shows its error, if any (checked by hand: a failed delete of a selected remote branch shows the Git error and the list stays the same). `can_delete` and `ask_delete` share `deletable_branch`. Declined: keeping only the tick in the prompt and deriving the remote branch at render time (the pruning in `show_refs` keeps the prompt from naming a branch that is gone, and not re-deriving is the safe direction); one parser for slash-named remotes (accepted in design D2). Correctness lens: nothing found.

- [x] 5.4 Decision of the user after the review: keep the upstream rule, and mark a remote branch whose name differs (design D7). Tests: `same_branch_name` (same name; another name; `origin/a/topic` is not `topic`). Checked by hand: `fix` (upstream `origin/main`) shows the bold label and the red line "Its name is not fix."; `topic2` (upstream `origin/topic2`) shows neither.

## 6. Slice: documents and final checks (blocked by 5)

- [x] 6.1 `README.md` note. `openspec/follow-ups.md`: 8.30 keeps only the rename.
- [x] 6.2 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo build --release`, and the tests with an empty `GIT_CONFIG_GLOBAL`. Result: 131 app tests and 298 gitcore tests passed (empty `GIT_CONFIG_GLOBAL`), clippy was clean, the release build passed, `openspec validate` passed.
