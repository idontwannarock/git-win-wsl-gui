## Why

When a branch, a tag, or HEAD changes outside the app (a terminal commit, a checkout, a fetch by another tool), the graph and the branch list keep the old state until the user triggers a reload by an action in the app (follow-ups 8.5). The working-tree list already refreshes every 2 s, so the two panels disagree.

## What Changes

- The periodic refresh of the active tab (every 2 s) and the refresh when a tab becomes active also list the refs of the repository. When the refs differ from the ones that the graph shows, the system reloads the history and the branch list (a branch, a tag, or HEAD changed).
- The check does not run while a command that the user started runs, and it does not start a second check or reload while one is running.
- A background tab still does nothing on its own.

## Capabilities

### Modified Capabilities
- `repo-tabs`: new requirement "The graph follows refs that change outside the app".

## Impact

- `crates/app/src/repo_view.rs`: `check_refs`, `finish_refs_check`, `refresh_all`, `refs_changed`; `reload_history` keeps its task in `GraphState.refs_task`.
- `crates/app/src/graph.rs`, `working.rs`: the field and the two callers (`activate`, `poll_working`).
- `crates/gitcore/src/refs.rs`: a test that pins the comparison (equal until a branch, tag, or HEAD changes).
- `openspec/follow-ups.md`: 8.5 done.
