## Why

The branch panel keeps a name input, a `Create` button, a `Checkout` button, and a `Delete` button on screen all the time. Follow-up 8.35 asks to move buttons into right-click menus. The user also asked to remove the name input from the permanent bottom-left corner. This change does the branch panel. The file lists (Stage, Unstage, Discard) come in the next change, `file-menu`.

## What Changes

- The panel shows no name input, no `Create` button, no `Checkout` button, and no `Delete` button when no box is open. The branch list gets the room.
- Create: the item `New branch` in the right-click menu of the branch panel (the header, or the empty part under the rows), or the key `Insert`, or the existing item `Create branch here` (commit row, branch row) opens a **create box**: the title "New branch", the line "Start: ...", an input, and the buttons `Create` and `Cancel`. The `Clear` button of the start line goes away: `Cancel` and open the box again.
- Checkout: the item `Checkout` in the right-click menu of a branch row (local or remote). `Enter` and double-click stay.
- Delete: the item `Delete` in the right-click menu of a branch row, or the key `Delete` on the focused list. The confirmation stays as it is.
- Rename: the item `Rename` stays. The key `F2` opens it too.
- The keys work when the branch list has focus and a branch is selected. A menu item selects its row first and then acts, so the menu acts on the row under the pointer.
- The boxes (create, rename, delete confirmation) are one state: at most one box shows. Selecting a branch closes the box.
- Not in this change: the file lists (Stage, Unstage, Discard, the `Delete` key there); that is `file-menu`.

## Capabilities

### New Capabilities
- None.

### Modified Capabilities
- `branches`: the requirements "Checkout", "Create branch", "Delete branch", and "Rename branch" change how the user reaches the action.
- `ui-theme`: "Keyboard access" names the new keys.

## Impact

- `crates/app/src/branches.rs`: one `Prompt` enum for the three boxes; the create box; the row menu; the panel menu; the keys; the removed buttons and input.
- `README.md`: the Branches section and the key table. `openspec/follow-ups.md`: 8.35 stays open for the file lists.
