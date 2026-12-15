## Context

`Working.action_task` marks a running command and `busy()` greys the buttons. The result line (`sync_note_line`) is one line of fixed height below the main area; it shows the remote text and Git errors of fetch, pull, and push.

## Decisions

- The busy text reuses the result line: it already has a fixed height, so a text that appears and goes away moves nothing (the spec "Stable layout of the result line"). No new element.
- `Working.start_action(label, task)` records the label and `Instant::now()`; `finish_action` clears both. `GraphState::start_action` also clears the old result (see `remote-result-clears`), and `RepoView::start_action` adds a one-shot timer that calls `cx.notify()` after `BUSY_DELAY` (100 ms), so the line redraws without polling.
- `label_when_due(label, elapsed)` is the one rule: the label shows when `elapsed >= BUSY_DELAY`. It is a pure function with tests (principle: test-behavior-not-implementation).
- A result of a remote command wins over the busy text. A remote command sets its result (`Fetching...`) at once and clears it at its end, as before.
- The labels are written at the call sites in the same style as the existing "Fetching..."; `Remote::running_text` keeps the three remote texts in one place.
- The loading texts of the history, the file list, and the diff stay.

## Risks

- The 100 ms timer fires also when the command already ended; the redraw is harmless.
- The pure rule is tested; the redraw wiring is checked by hand with a slow `pre-commit` hook, because the app has no gpui test harness.