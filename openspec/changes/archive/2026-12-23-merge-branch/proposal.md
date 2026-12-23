## Why

The app cannot merge a branch, so the user must open a terminal for a daily action (roadmap item 6). The conflict screen that a stopped merge needs exists since roadmap item 5.

## What Changes

- The menu of a branch row gets `Merge into current branch`, for local and remote branches.
- A box in the branch panel asks "Merge <branch> into <current>?", with the check box "Always create a merge commit" (off at the start), `Merge`, and `Cancel`.
- A merge with conflicts opens the Changes tab, where the conflict screen shows it. It is not an error.
- A merge with nothing to do says so in the result line.
- The keymap gets the action `branch.merge`, without a default key.

## Capabilities

### Modified Capabilities
- `branches`: new requirement "Merge branch".
- `keyboard`: `branch.merge` is a menu action without a default key.

## Impact

- `crates/gitcore/src/merge.rs`: `merge`, `MergeOutcome`.
- `crates/app/src/branches.rs`: the menu item, the box, the action.
- `crates/app/src/keymap.rs`: the row `branch.merge`.
- `crates/app/src/sync.rs`: the text for a merge with nothing to do.
- `README.md`, `openspec/follow-ups.md`.
