## Why

Follow-up 8.34. In the Changes tab, the discard question (`Discard`, `Discard all changes`, `Remove all untracked files`, hunk and line discards) shows below the Unstaged list. The Staged list and the Unstaged list each take half of the free height, so a question of about 55 px moves the "Unstaged" header and every row of the Unstaged list up by about 30 px. Hand checks of earlier changes clicked the wrong row after `Cancel` for this reason.

## What Changes

- The discard question shows inside the area of the Unstaged list, at its bottom. The Unstaged list becomes shorter and scrolls. The "Staged" header, the "Unstaged" header, the rows at the top of both lists, and the commit box stay where they are.

Not in this change: the error line of a failed commit (it sits in the commit box and still shrinks both lists), and the result line of a remote command above the branch list (follow-up 8.26). The branch panel needs no change: its list starts at the top, so its question only shortens the list.

## Impact

- `crates/app/src/working.rs`: the layout of the Changes lists.
- Spec `working-tree`: new requirement `Stable layout of the discard question`.
- `openspec/follow-ups.md`: 8.34 done.
