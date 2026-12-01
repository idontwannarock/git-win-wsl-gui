## Context

`DeletePrompt { name, mode }` in `crates/app/src/branches.rs` holds the delete confirmation of a local branch. `confirm_delete` runs `branch -d` or `branch -D` in the background and takes the shared busy state `working.action_task`. `crates/gitcore/src/remote.rs` runs Fetch, Pull, and Push with `GIT_TERMINAL_PROMPT=0` (and `WSLENV` for WSL) through `run_network`. `RefLabel` has no upstream. The ref names of remote branches are `<remote>/<branch>`, and the branch part can hold `/`.

## Goals / Non-Goals

**Goals:** delete a remote branch from the panel without a terminal; show the user which remote branch goes away; never delete a remote branch when the local delete was refused.

**Non-Goals:** rename; tags; several branches at once; a `--force` or lease mode (Git has none for a delete).

## Decisions

**D1. Read the upstream with the refs.** `for-each-ref` gets a fifth field `%(upstream:short)`, and `RefLabel.upstream: Option<String>` holds it for local branches (empty gives `None`; remote branches and tags always `None`). Alternative: ask Git for the upstream when the user presses `Delete`. Rejected: an asynchronous step in the middle of opening a confirmation, and one more state. The refs are already read every time the history loads, so the confirmation is built at once from data that the panel has. (minimize-reader-load)

**D2. One pure rule picks the remote branch.** `remote_counterpart(local, upstream, remote_branches) -> Option<String>` returns:
1. `upstream`, when it is one of `remote_branches` (an upstream that is a local branch, or a remote branch that no longer exists, is skipped);
2. else the names in `remote_branches` of the form `<remote>/<local>` where `<remote>` has no `/` (the split is at the first `/`): the only one, or the one on `origin` when there are several;
3. else `None`.
Remote names with a `/` are rare. For them rule 2 finds nothing, which is the safe side: no box, no wrong delete. `remote_branches` holds the names of the `RemoteBranch` labels, so the rule never offers a branch that the last fetch no longer shows. (model-the-domain: one place for the rule; boundary-discipline)

**D3. Split the remote name inside gitcore.** `delete_remote_branch(location, "origin/feature/x")` runs `git remote`, takes the longest remote name `r` such that the name starts with `r/`, and runs `git push r --delete refs/heads/feature/x` through `run_network`. The full `refs/heads/` name makes a branch named `-x` safe. It also avoids a real hazard that we measured with Git: `git push origin --delete topic` deleted the remote **tag** `topic` when the branch `topic` was already gone. With the full name, a branch that is already gone makes Git print a warning and exit 0, and it removes the stale remote-tracking branch: the user gets what they asked for (the branch is gone), so the spec treats it as success. If no remote matches, the function returns an error and runs no push. The UI only handles the short name `origin/feature/x` that it shows to the user. Alternative: store the remote name next to every remote label. Rejected: more fields everywhere for one use.

**D4. The local delete runs first.** With the box on, `confirm_delete` deletes the local branch, and starts the remote delete only if that succeeded. If `branch -d` refuses (not merged), the remote branch stays and the prompt opens again, as today. Alternative: remote first. Rejected: the remote delete cannot be undone from this app, and it would skip the merged check that protects the user. If the remote delete fails after the local delete worked, the local branch is already gone: the app shows the Git error and the panel shows the new list. (fix-root-causes is not the point here; this is a fail-safe order.)

**D5. The prompt becomes an enum.** `DeletePrompt::Local { name, mode, remote: Option<AlsoRemote> }` with `AlsoRemote { name, ticked }`, and `DeletePrompt::Remote { name }`. A remote prompt has no `mode`, so `Force` cannot be set on it. Alternative: one struct with `Option` fields. Rejected: it allows a remote prompt with a force mode. (type-system-discipline)

**D6. Seams for tests.**
- `parse_refs` with the new field (pure).
- `remote_counterpart` (pure): upstream wins; upstream that is local, or gone, is skipped; same name; several remotes; `origin` wins; a slash in the name; none.
- `delete_remote_branch` on a bare repository as the remote (real Git): a plain branch; a branch with `/`; a name that starts with `-`; a branch that is not on the remote gives the Git error; a remote name with `/`.
- Prompt state in the panel (pure): which selection can be deleted; the box appears with a counterpart and not without; ticking.
- The wiring and the texts are checked by hand with the real exe on a temporary local repository and a bare remote (prove-it-works).

**D7. A different name is marked, the rule stays.** The user kept "the upstream wins" after we showed that `git checkout -b fix origin/main` gives `fix` the upstream `origin/main`, so a tick on `fix` would delete `origin/main` from the server. The box is off at the start and names the branch. We add a mark: when the branch part of the remote branch differs from the local name (`same_branch_name`, one pure function that `remote_counterpart` also uses for its same-name rule), the label is bold and a red line says "Its name is not <local>." Alternative: color the label. Rejected: the check box ignores the text color of its parent, so only the bold weight reached the label; a separate red line shows. (minimize-reader-load: one rule, two uses)

## Risks / Trade-offs

- The upstream field costs one more `for-each-ref` field for every refs read. It is cheap; no benchmark (decided earlier: no benchmarks).
- A remote branch that others use disappears for them. The confirmation says that the remote server changes, and names the branch.
- A remote with an unusual name has no box. Accepted (D2).
