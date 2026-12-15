## Why

The result line of a remote command ("Fetched", "Pushed", or a Git error) stays until the next remote command. After the user stages a file or commits, the old line still shows and looks like the result of the new action (follow-ups 8.27).

## What Changes

- The result line goes away when the user starts any other action that runs in the background: stage, unstage, discard, commit, checkout, create, rename or delete a branch.
- A new remote command still replaces the line with its own "Fetching...".

## Capabilities

### Modified Capabilities
- `remote-sync`: new requirement "The result line goes away with the next action".

## Impact

- `crates/app/src/graph.rs`: `GraphState::start_action` clears the line and keeps the task.
- `crates/app/src/working.rs`, `branches.rs`, `sync.rs`: the seven places that start a background action call it.
- `openspec/follow-ups.md`: 8.27 done.
