## Why

The user can discard a whole file or all tracked files, but not one hunk (one `@@` block of a diff). To drop one block of a big change, the user must edit the file by hand. Follow-up 8.31 asks for it. The user chose to split 8.31: this change is "discard one hunk"; "discard selected lines" is a later change.

## What Changes

- The diff of an unstaged file gets a right-click menu with the item `Discard this hunk`. The hunk is the one that holds the line under the pointer.
- The item is disabled when the pointer is on no hunk line, when the app is busy, and when the diff is not the diff of an unstaged modified or deleted file (staged diff, untracked file, binary file). The diff of a commit has no such menu.
- The item opens a confirmation "Discard this hunk of `<name>`?" with `Discard` and `Cancel`.
- `Discard` reverses that hunk in the work tree with `git apply -R`. Other hunks of the file stay. Staged changes stay.
- If the file changed since the diff was drawn, Git refuses the patch, the app shows the git error, and nothing changes.
- Not in this change: discard of selected lines (follow-up 8.31, second part), stage or unstage of a hunk.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `working-tree`: new requirement "Discard a hunk".

## Impact

- `crates/gitcore`: new module `hunk` (find the hunk of a line, cut one hunk out of a patch, discard it) and `run_with_input` in `exec.rs` to give a patch to `git apply` on stdin.
- `crates/app/src/working.rs`: `DiscardTarget::Hunk`, the hovered line of the diff, the right-click menu, the confirmation text.
- `README.md` Changes note. `openspec/follow-ups.md`: 8.31 keeps only "discard lines".
