## Why

A slow or stuck remote keeps the buttons disabled until Git ends, and closing the tab leaves the Git process running (follow-ups 8.23).

## What Changes

- While Fetch, Pull, or Push runs, its button reads `Cancel` and stays enabled; the other buttons stay disabled. `Cancel` ends the Git process and its children. The result line shows `Cancelled`.
- Closing the tab (or any change that drops the repository view) ends a running remote command.
- After a cancelled Fetch or Pull the history reloads (refs may have moved); after a cancelled Push it does not.

## Capabilities

### Modified Capabilities
- `remote-sync`: requirement "Remote commands show a busy state and never wait at a terminal" (the running button), new requirement "A running remote command can be cancelled".

## Impact

- `crates/gitcore/src/exec.rs`: `Cancel`, `run_cancellable`, `CommandError::Cancelled`.
- `crates/gitcore/src/remote.rs`: `fetch`, `pull`, `push_upstream`, `push_to` take `&Cancel`.
- `crates/app/src/sync.rs`, `graph.rs`: `RunningRemote` (cancels on drop), `cancel_remote`, the button, `SyncNote::Cancelled`.
- `openspec/follow-ups.md`: 8.23 done; roadmap item 4 done.
