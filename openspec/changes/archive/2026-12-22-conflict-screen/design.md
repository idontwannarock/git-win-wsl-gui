## Context

`read_status` already lists conflicted files as `FileState::Conflicted` in the unstaged group. The app polls the status every 2 s for the active tab. Nothing reads the state of a merge, rebase, cherry-pick, or revert.

## Decisions

- Detect from the state files that `git status` itself uses: `rebase-merge`, `rebase-apply` (without `applying`, which is `git am`), `MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REVERT_HEAD`, `sequencer/todo`. One process, `git rev-parse --git-path ...`, prints where they are, so a linked worktree works; the app then looks for the files, through `\\wsl.localhost` for a WSL repository (`RepoLocation::open_git_path`).
- Rejected: asking Git for the refs `MERGE_HEAD`, `REBASE_HEAD`, `CHERRY_PICK_HEAD`, `REVERT_HEAD`. Checked with Git 2.56, this is wrong in five cases: `REBASE_HEAD` stays after a finished rebase; a rebase stopped by a failed `--exec` has none; a sequence of cherry-picks loses its ref after a plain commit; a conflict inside `rebase --rebase-merges` also has `MERGE_HEAD`; a branch may have such a name. Each case has a test.
- A rebase is looked for first, because a merge or a cherry-pick can run inside it.
- The operation is read in the same background task as the status, so one poll gives one consistent picture; a failed read counts as no operation.
- `Working.stopped: Option<Stopped>` holds the operation and whether `Abort` was asked, so a question without an operation cannot exist. `Stopped::updated` drops the question when the operation changes.
- `continue_operation` sets `GIT_EDITOR=true`, in WSL too (`RepoLocation::command_with_env`, shared with the remote commands), so no editor opens.
- A rebase or a sequence can stop again on its next commit. This is a normal step: `continue_operation` returns success when Git stops with conflicts, and the line shows the new count. Any other failure shows the message of Git.
- The conflicted files stay in the Unstaged list with `!`. Staging a file marks it resolved (Git's own rule).
- The commit box is not changed. A commit there ends a merge. In a rebase or a sequence it only makes the commit, and the line stays for `Continue`.
- `Abort` asks in the line itself: the question takes the place of the status text, so the lists do not move. `Cancel` takes the place of `Abort`, and the confirming `Abort` takes the place of `Continue`, so a double click on `Abort` does not confirm.
- Both actions reload the history when they end, because the refs check does not see a detached `HEAD` that moves.
- The right-click menu on the line holds the two actions (every new action has a menu item). No key: only frequent actions get one.
- A conflicted file shows a message in place of its diff, decided by `diff_unavailable`; no `git diff` runs for it (8.10).

## Risks

- One more process per poll (`rev-parse`). Accepted.
- An open question stays when one operation ends and another of the same kind stops between two polls. Accepted: rare, and the question names the kind.
- Until the roadmap items for merge and the others exist, the state only appears for operations that the user starts in a terminal.
