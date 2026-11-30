## Why

The user can discard a whole file, all tracked files, or one hunk. The user cannot discard a few lines of a hunk. To drop two lines of a big hunk, the user must edit the file by hand. Follow-up 8.31 (second part) asks for it. The user chose these rules: the diff already selects lines, a selection may cross hunks, and no selection means the item is grey.

## What Changes

- The diff of an unstaged file gets a second item in its right-click menu: `Discard selected lines`. The user selects lines with the diff itself: press and drag on the line numbers, or `Shift` with the up or down key.
- The item is disabled when no line is selected, when the selection holds no added or removed line (context lines only), when the app is busy, and when the diff is not the diff of an unstaged modified or deleted file (staged diff, untracked file, binary file).
- A selection may cross hunks. Every selected added or removed line is discarded.
- The item opens a confirmation "Discard the selected lines of `<name>`?" with `Discard` and `Cancel`.
- `Discard` reverses only the selected added and removed lines in the work tree with `git apply -R`. Other lines, other hunks, and staged changes stay.
- If the file changed since the diff was drawn, Git refuses the patch, the app shows the git error, and nothing changes.
- Not in this change: stage or unstage of lines, a keyboard shortcut for the item.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `working-tree`: new requirement "Discard selected lines".

## Impact

- `crates/gitcore/src/hunk.rs`: new `LineSpan` and `lines_patch(patch, span)` that cut a patch down to the selected lines; `discard_hunk` is renamed `discard_patch`, because it now applies any one-file patch in reverse.
- `crates/app/src/working.rs`: `DiscardTarget::Lines`, the selection read from the diff state, the second menu item, the confirmation text.
- `README.md` Changes note. `openspec/follow-ups.md`: 8.31 is done except bulk removal of untracked files.
