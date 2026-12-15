## Context

`choose_folder` ignored every result except a picked folder: `let Ok(Ok(Some(paths))) = picked.await else { return }`. The picker returns a channel result; the inner result is an error when the shell dialog fails.

## Decisions

- `folder_choice(result)` maps the result to `Open(path)`, `Cancelled`, or `Failed(message)`. It is generic over the error type so a test needs no platform error (principle: test-behavior-not-implementation).
- A failure shows `Notification::error` of gpui-component. `Root` already draws the notification layer, so the shell needs no new element or state.
- A dropped channel (the outer error) stays silent: it carries no reason and happens when the window closes.
- The failure path cannot be forced on a real Windows shell; it is covered by unit tests, and the cancel path gets a hand check.
