## Context

`Working.action_task` marks a running command and `busy()` greys the buttons. The result line (`sync_note_line`) is one line of fixed height below the main area; it shows the remote text and Git errors of fetch, pull, and push.

## Decisions

- The busy text reuses the result line: it already has a fixed height, so a text that appears and goes away moves nothing (the spec "Stable layout of the result line"). No new element.
- `Working.running` is one `Option<RunningAction>` with the label, the start time, the delay, and the task, so the task and the label cannot disagree; `busy()` is `running.is_some()`. `RepoView::start_action_after(label, delay, task, cx)` clears the old result (see `remote-result-clears`), stores the action, and arms a one-shot timer that calls `cx.notify()` a little after the delay (`REDRAW_MARGIN`, 10 ms, so the timer cannot fire before the delay has passed). `start_action` is `start_action_after` with `BUSY_DELAY` (100 ms).
- `label_when_due(label, elapsed, delay)` is the one rule: the label shows when `elapsed >= delay`. It is a pure function with tests (principle: test-behavior-not-implementation).
- Fetch, pull, and push use a zero delay, so "Fetching..." shows at once as before; their `Done` or `Failed` result still sits in `SyncNote` and wins over the busy text.
- The labels are written at the call sites; `Remote::running_text` keeps the three remote texts in one place.
- The loading texts of the history, the file list, and the diff stay.

## Risks

- The timer fires also when the command already ended; the redraw is harmless.
- A local branch delete that also deletes the remote branch starts a second action; the text can blank for one delay between the two. Cosmetic.
- The pure rule is tested; the redraw wiring is checked by hand with a slow `pre-commit` hook, because the app has no gpui test harness.
