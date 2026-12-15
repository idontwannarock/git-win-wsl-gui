## Context

Every background action stores its task in `Working.action_task`; the result line lives in `GraphState.sync_note`. Seven places assign `action_task` (stage family, commit, checkout, create, rename, delete, remote delete) and `sync` assigns it too.

## Decisions

- One method `GraphState::start_action(task)` sets `action_task` and clears `sync_note`. All seven non-sync places call it, so the rule is in one place (principle: model-the-domain). `Working.action_task` stays a public field; a new action must call `start_action` and not assign the field.
- `sync` calls `start_action` first and sets `SyncNote::Running` after it.
- The line is cleared at the start of the action, not at its end, because the old text is wrong from the moment the user acts.
- No unit test: the rule is wiring between gpui tasks and the view, and the app has no gpui test harness. The check is a real-key hand check on the release build.

## Risks

- A failed action shows no Git error in the result line; those errors have their own places (`branches.error`, `commit_error`). Unchanged.
