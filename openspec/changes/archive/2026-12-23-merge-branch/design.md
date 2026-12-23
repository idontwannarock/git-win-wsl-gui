## Context

The roadmap fixed the behavior: the menu item, the question in the panel, the check box, no automatic undo, no default key. The conflict screen shows a stopped merge.

## Decisions

- The command is `git merge --no-edit --commit --no-squash [--no-ff] <branch>`. `--commit --no-squash` wins over `branch.<name>.mergeOptions`, which could leave the merge staged without a commit. With the box off the app passes no flag, so `merge.ff` of the user decides. With the box on, `--no-ff` wins over that setting.
- The branch goes to Git by its short name, so the message is "Merge branch 'topic'" as in a terminal. The full name gives "Merge branch 'refs/heads/topic'". When the short name means something else (a tag of the same name), the full name is used.
- `merge` returns `Merged`, `UpToDate`, or `Stopped`. It compares `HEAD` before and after, and does not read the text of Git, which depends on the language.
- A failure that leaves conflicted files and a merge in progress is `Stopped`; `continue_operation` uses the same rule (`stopped_on_conflicts`). Conflicts alone are not enough: a failed `git stash pop` leaves some, and Git then refuses to start a merge. Any other failure shows the message of Git in the panel.
- A stopped merge opens the Changes tab, because the next step of the user is there. The keyboard focus does not move: the user may type a commit message or use another repository tab at that time.
- The app checks that the current branch is still the one in the question just before it merges, because a terminal can change it. If not, nothing is merged and the panel says so.
- The question holds both branch names. It closes when the merged branch is gone or the current branch changes, so the text is always true.
- The item is grey for the current branch, without a current branch (a detached `HEAD`), while a command runs, and while an operation is stopped.
- A failed merge does not open the question again: nothing in the box would fix the cause.

## Risks

- A branch that moves between the question and `Merge` is merged at its new commit. Accepted: the question names the branch, not a commit.
- With `rerere.autoupdate` Git can stop a merge with every conflict already resolved. The app then shows the message of Git and does not open the Changes tab; the stopped merge shows there.
- A commit hook or a signing program can stop a merge without a conflict. The app then shows the message of Git, and the Changes tab shows the merge as stopped.
