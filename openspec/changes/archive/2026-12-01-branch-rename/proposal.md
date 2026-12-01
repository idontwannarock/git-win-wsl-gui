## Why

The branch panel cannot rename a branch. The user must open a terminal and run `git branch -m <old> <new>`. Follow-up 8.30 asks for it. The user chose the place: the right-click menu of a branch row, then a confirmation box with an input.

## What Changes

- The right-click menu of a local branch row gets the item `Rename`. A remote branch row does not get it.
- `Rename` opens a box in the branch panel: the title "Rename `<name>`", an input that holds the old name, and the buttons `Rename` and `Cancel`.
- `Rename` runs `git branch -m -- <old> <new>`. It works on the current branch too. HEAD follows the renamed branch.
- `Rename` is disabled when the input is empty or holds only spaces, and while Fetch, Pull, Push, or another branch command runs.
- When Git refuses the new name (it exists, or it is not valid), the box stays open and the app shows the Git error.
- The rename changes only the local branch. The remote branch keeps its name, and the upstream setting of the branch still names the old remote branch. The delete confirmation already marks a remote branch with another name.
- Not in this change: rename on the remote server, overwrite a branch that exists (`-M`), rename a tag.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `branches`: new requirement "Rename branch".

## Impact

- `crates/gitcore/src/branch.rs`: `rename`.
- `crates/app/src/branches.rs`: the rename state, the menu item, the box, the confirm path.
- `README.md` note. `openspec/follow-ups.md`: 8.30.
