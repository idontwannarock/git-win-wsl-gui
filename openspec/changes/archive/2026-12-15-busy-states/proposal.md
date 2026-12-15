## Why

The spec `repo-access` says that a git command which takes more than 100 ms shows a busy state for that panel. Opening a repository and the remote commands show one; staging, unstaging, discarding, commit, checkout, and the branch commands only grey out their buttons, so a slow command (a pre-commit hook, a big repository, a network drive, WSL) looks like a frozen app (follow-ups 8.2).

## What Changes

- When a command that the user started (stage, unstage, discard, remove untracked files, commit, amend, checkout, create, rename, delete a branch, delete a remote branch) runs longer than 100 ms, the result line shows its name: "Staging...", "Committing...", "Checking out...". A faster command shows nothing, so a quick `Space` does not flicker.
- The text goes away when the command ends.
- Fetch, pull, and push keep their text, which shows at once (a zero delay).
- The loading texts of the history, the file list, and the diff already exist and do not change.

## Capabilities

### Modified Capabilities
- `repo-access`: the scenario "Slow command" is made exact; new scenario "Fast command".

## Impact

- `crates/app/src/working.rs`: `Working.running` keeps the label, the start time, the delay, and the task of the running command (it replaces `action_task`); `RepoView::start_action` arms a redraw after the delay; `label_when_due`.
- `crates/app/src/branches.rs`, `sync.rs`: the callers pass a label; `SyncNote` loses `Running`.
- `openspec/specs/remote-sync/spec.md`: the definition of the result line also names the busy text (wording only, not in a delta).
- `crates/app/src/sync.rs`: the result line shows the busy text when it has no result.
- `openspec/follow-ups.md`: 8.2 done.
