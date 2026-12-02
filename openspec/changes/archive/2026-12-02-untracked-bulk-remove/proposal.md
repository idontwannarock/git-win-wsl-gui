## Why

Follow-up 8.31: the user cannot remove all untracked files at once. Today `Discard` removes one untracked file, and `Discard all changes` keeps every untracked file. A work tree with many build leftovers or new files needs one file-by-file `Discard` per file.

## What Changes

- The right-click menu of the Unstaged group header gets a second item, `Remove all untracked files`.
- The item asks for confirmation. The question shows the number of untracked files: "Remove 3 untracked files?".
- After the user confirms, the app deletes every untracked file that the Unstaged list shows. It does not touch tracked files, staged changes, ignored files, or empty folders.
- The item is grey while a command runs and when the Unstaged list has no untracked file.
- `Discard all changes` stays as it is and keeps untracked files.

Not in this change: a key for the header menu (`Discard all changes` has none either), undo (follow-up 8.32), removal of ignored files, and removal of empty folders.

## Impact

- `crates/gitcore/src/index.rs`: new `remove_untracked`.
- `crates/gitcore/src/status.rs`: new `WorkingFile::is_untracked`.
- `crates/app/src/working.rs`: new discard target, menu item, question.
- Spec `working-tree`: new requirement `Remove all untracked files`.
- `README.md`: the Changes section.
