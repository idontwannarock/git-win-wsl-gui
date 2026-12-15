## Why

The spec `repo-access` says that a git command which takes more than 100 ms shows a busy state for that panel. Opening a repository and the remote commands show one; staging, unstaging, discarding, commit, checkout, and the branch commands only grey out their buttons, so a slow command (a pre-commit hook, a big repository, a network drive, WSL) looks like a frozen app (follow-ups 8.2).

## What Changes

- When a command that the user started (stage, unstage, discard, remove untracked files, commit, amend, checkout, create, rename, delete a branch, delete a remote branch) runs longer than 100 ms, the result line shows its name: "Staging...", "Committing...", "Checking out...". A faster command shows nothing, so a quick `Space` does not flicker.
- The text goes away when the command ends.
- Fetch, pull, and push keep their text, which shows at once.
- The loading texts of the history, the file list, and the diff already exist and do not change.

## Capabilities

### Modified Capabilities
- `repo-access`: the scenario "Slow command" is made exact; new scenario "Fast command".

## Impact

- `crates/app/src/working.rs`: `Working` keeps the label and the start time of the running command; `RepoView::start_action` arms a redraw after 100 ms; `label_when_due`.
- `crates/app/src/graph.rs`, `branches.rs`, `sync.rs`: the callers pass a label.
- `crates/app/src/sync.rs`: the result line shows the busy text when it has no result.
- `openspec/follow-ups.md`: 8.2 done.