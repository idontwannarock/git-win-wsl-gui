## Why

When the system folder picker fails (for example the shell dialog cannot start), the `+` button and the `Open repository...` button do nothing and show nothing (follow-ups 8.12). The user cannot tell a failure from a cancel.

## What Changes

- A failed folder picker shows an error notification with the reason. A cancel stays silent.
- Follow-ups 8.3 is closed as not a defect: the app has one selection and no separate focused row, so `Space` in a list without a selected row does nothing, like `Up` and `Down` need a first step.

## Capabilities

### Modified Capabilities
- `repo-tabs`: new requirement "A failed folder picker shows an error".

## Impact

- `crates/app/src/shell.rs`: `choose_folder` uses `folder_choice` and `window.push_notification`.
- `openspec/follow-ups.md`: 8.12 done, 8.3 closed.