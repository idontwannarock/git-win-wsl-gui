## Why

The first push of a branch always goes to `origin`. A repository with another remote name, or with several remotes, fails or pushes to the wrong place (follow-ups 8.24).

## What Changes

- A branch with an upstream pushes to it, as before.
- A branch without an upstream counts the remotes. No remote: the app says so in plain words and runs no push. One remote: the push goes to it and sets it as the upstream. Two or more: the bottom line shows `Push to:` with one button per remote (`origin` first, the others sorted by name) and `Cancel`; a button pushes to that remote and sets the upstream.
- Any other action closes the choice.

## Capabilities

### Modified Capabilities
- `remote-sync`: requirement "Push".

## Impact

- `crates/gitcore/src/remote.rs`: `plan_push`, `push_upstream`, `push_to` replace `push`.
- `crates/app/src/sync.rs`, `graph.rs`, `working.rs`: `run_remote`, `push_to_remote`, `cancel_push_choice`, `GraphState.push_choice`, the choice line.
- `openspec/follow-ups.md`: 8.24 done.
