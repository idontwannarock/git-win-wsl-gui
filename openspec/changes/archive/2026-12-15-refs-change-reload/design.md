## Context

`graph.refs` holds `by_commit(list_refs(..))` of the last load. `poll_working` runs `git status` every 2 s for the active tab. Design D4 of `v1-core` said to restart the log on a ref change.

## Decisions

- Compare the data that the UI shows, not a derived hash: `by_commit(list_refs(location))` against `graph.refs`. `RefLabel` and the grouped map already implement equality, and `by_commit` sorts the labels, so equality is stable (a test in `refs.rs` pins it: equal until a branch or a tag is added or removed, HEAD moves, or a branch moves). `refs_changed(fresh, shown)` is the one decision (a failed listing never reloads) and has tests; the wiring (`check_refs`, the slot, the two callers `refresh_all`) has no automated test, because the app has no gpui harness; the hand check covers it. Principle: model-the-domain, one structure for "the refs".
- The check runs next to the status refresh (the poll and the tab activation), as one more `git for-each-ref` per 2 s for the active tab only. A background tab stays quiet.
- A difference calls `reload_history`, the same path as after an action in the app. It reloads the branch list and restarts the log, and scrolls to the top (as after any reload).
- `GraphState.refs_task` holds either a check or a reload, so a slow reload is not restarted by the next poll, and a reload that an action starts replaces a check that is running.
- A failed listing changes nothing: a vanished repository shows its error through the status refresh.
- No debounce or file watcher: a 2 s poll is the same model as the status refresh.

## Risks

- A check that runs when the user starts a command can finish while the command runs and start a reload; the reload of the command replaces it (replacing the slot drops and cancels the old task). A second reload cancels the first reload: `reload_history` is no longer detached.
- One more process every 2 s on the active tab; on WSL it runs through `wsl.exe`.
- The reload scrolls the graph to the top and closes the commit detail pane (`replace_history` clears `rows` and `detail`), so an outside change while the user reads old history moves the view. Accepted: the same happens after the user's own actions.
- `poll_working` skips the whole refresh (status and refs) while a status read runs, so a slow WSL status delays the refs check.
