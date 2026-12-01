## Why

The branch panel deletes only local branches. To remove a branch from the remote server, the user must open a terminal and run `git push origin --delete <name>`. Follow-up 8.30 asks for it. The user chose these rules: the delete confirmation gets a box "Also delete the remote branch"; the remote branch is the upstream of the local branch, or else the remote branch with the same name; the confirmation always shows which remote branch it will delete; and a selected remote branch can be deleted with `Delete`.

## What Changes

- A local branch that has a remote branch gets a second box in its delete confirmation: `Also delete the remote branch <remote>/<name>`, off at the start. The box names the remote branch.
- The remote branch of a local branch is its upstream, when the upstream is a remote branch that exists. If there is no such upstream, it is the remote branch with the same name: the only one, or the one on `origin` when several remotes have one. If there is none, the box is absent.
- With the box on, the app deletes the local branch first. It deletes the remote branch only when the local delete succeeded. So `Force` off still protects a branch that is not merged.
- `Delete` also works on a selected remote branch. The confirmation says "Delete the remote branch `<remote>/<name>`?", says that this changes the remote server, and has no `Force` box (Git has no force mode for it). `Delete` runs `git push <remote> --delete <name>`.
- The remote delete never asks for a password at a terminal, and it shares the busy state of Fetch, Pull, and Push.
- Not in this change: rename a branch (8.30 keeps it open), delete a tag, delete several branches at once.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `branches`: the requirement "Delete branch" now covers the remote branch.

## Impact

- `crates/gitcore/src/refs.rs`: `RefLabel` gets `upstream`; the `for-each-ref` format gets `%(upstream:short)`.
- `crates/gitcore/src/branch.rs`: `remote_counterpart` (pure rule).
- `crates/gitcore/src/remote.rs`: `delete_remote_branch`.
- `crates/app/src/branches.rs`: the delete prompt, the new box, the remote-only prompt, the confirm path.
- `README.md` note. `openspec/follow-ups.md`: 8.30.
