## Why

Follow-up 8.33. When the user amends a commit that is already pushed, the next `Push` is refused by Git, because the history of the branch changed. The app never forces a push. The user finds this out only at `Push`, and the app gives no way to fix it.

## What Changes

- When amend is on and the head commit is already in the upstream branch, the commit box shows a warning line. The line says that the commit is pushed and that `Push` will be refused after the amend.
- The warning is information only. The user can still amend.
- The head commit counts as pushed when the branch has an upstream and is 0 commits ahead of it. No new Git command is needed: the app already reads the ahead and behind counts.

Not in this change: a force push, a confirmation step, a check against other remote branches.

## Impact

- `crates/app/src/working.rs`: a function `head_is_pushed` and the warning line in the commit box.
- Spec `working-tree`: new requirement `Warn before amending a pushed commit`.
- `README.md`, `openspec/follow-ups.md`: 8.33 done.
