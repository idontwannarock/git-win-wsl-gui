## Why

The user wants clean panels: an action that needs a target (a file) appears after the matching operation, and only global or high-frequency actions stay on screen (the model is Fork). `branch-menu` did the branch panel. This change does the file lists of the Changes tab (follow-up 8.35, second half). Today a single file can be staged or unstaged only by the `Space` key, so a mouse user has no way to do it, and `Discard` is a resident button.

## What Changes

- Right-click a file row in the Unstaged list: `Stage` and `Discard`. Right-click a file row in the Staged list: `Unstage`. A menu item selects its row first and then acts, so it acts on the row under the pointer.
- `Discard` is grey for a file that cannot be discarded (a conflicted file, an added, renamed, or copied file). A row of the Staged list has only `Unstage`. All items are grey while a command runs.
- The key `Delete` on the focused Unstaged list asks to discard the selected file (the same question as before). `Space` stays for stage and unstage.
- The `Discard` button goes away. The confirmation question appears as before, after the user chose `Discard` or pressed `Delete`.
- Stays resident: `Stage all` (a group action), the commit message box, `Amend`, and `Commit` (high frequency), and the right-click items of the "Unstaged" header and of the diff.
- Not in this change: the commit message box (kept resident on purpose).

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `working-tree`: "Stage and unstage by file" and "Discard file changes" change how the user reaches the action.
- `ui-theme`: "Keyboard access" names the `Delete` key of the file list.

## Impact

- `crates/app/src/working.rs`: the file row menu, `file_actions` (pure rule), the `Delete` key, the removed `Discard` button.
- `README.md`: the Changes section and the key table. `openspec/follow-ups.md`: 8.35 done.
