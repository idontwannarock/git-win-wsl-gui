## Why

Follow-up 8.26. The result line of a remote command ("Fetching...", "Fetched", "Pushed", or a Git error) sits between the toolbar and the main area. When it appears, it pushes the branch list and the whole main area down by about 20 px. The user can click a wrong row right after pressing `Fetch`, `Pull`, or `Push`.

## What Changes

- The result line moves to the bottom of the repository view, below the main area. It always takes one line of height, also when it has no text (the empty line holds a no-break space, so the font sets the height). A short result ("Fetching...", "Fetched", "Pulled", "Pushed") therefore moves nothing.
- A Git error can have many lines. It grows the line up to 120 px, and it scrolls above that. Only an error moves the bottom of the main area, because the line is below the main area and takes height from it.

Not in this change: a way to hide the line, and a different place for errors (a dialog or the toolbar).

## Impact

- `crates/app/src/repo_view.rs`: the line moves below the main area.
- `crates/app/src/sync.rs`: `sync_note_line` always returns the element and reserves one line.
- Spec `remote-sync`: new requirement `Stable layout of the result line`.
- `openspec/follow-ups.md`: 8.26 done.
