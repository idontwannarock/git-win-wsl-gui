## Why

When the system folder picker fails (for example the shell dialog cannot start), the `+` button and the `Open repository...` button do nothing and show nothing (follow-ups 8.12). The user cannot tell a failure from a cancel.

## What Changes

- A failed folder picker shows an error notification with the reason. A cancel stays silent.
- Follow-ups 8.3 is closed as not a defect: the app has one selection and no separate focused row. `Space` stages or unstages the selected row of the focused list; in a list that holds no selected row it does nothing, and `Up` or `Down` selects the first row. The spec `working-tree` says so.

## Capabilities

### Modified Capabilities
- `repo-tabs`: new requirement "A failed folder picker shows an error".
- `working-tree`: the `Space` sentence names the selected row of the focused list (wording only, not in a delta).

## Impact

- `crates/app/src/shell.rs`: `choose_folder` uses `folder_choice` and `window.push_notification`.
- `openspec/follow-ups.md`: 8.12 done, 8.3 closed.
