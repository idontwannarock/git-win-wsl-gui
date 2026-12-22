## Context

`run_command` waits in `Command::output()`. The thread that runs it cannot be stopped, and dropping the gpui task does not stop a thread that already runs.

## Decisions

- A `Cancel` value (one atomic with three states: not requested, requested, killed) is shared by the app and the thread that runs the command. The thread polls the child every 25 ms and, when cancel is requested, kills the process tree with `taskkill /PID <id> /T /F` and then `Child::kill`. The owner of the `Child` does the kill, so a reused process id cannot be hit.
- `killed` is a separate state from `requested`: a cancel that arrives after the command ended on its own changes nothing, and the result stays what Git returned. Only a killed command returns `CommandError::Cancelled`.
- WSL: killing `wsl.exe` ends the Linux `git` and its helper (checked by hand with a `git remote-ext` sleep process). A test with a WSL repository asserts `Cancelled`.
- `RunningRemote { remote, cancel }` lives in `GraphState` and cancels on drop. Closing a tab drops the view and so ends the process. `finish_sync` clears it first, so the drop of a finished command only sets a flag nobody reads.
- The running button becomes `Cancel` (the roadmap rule); no menu item or key: the button is the only place that starts the command, and Cancel is its second state.
- `plan_push` (`git remote`, `rev-parse`) is local and fast and is not cancellable; the push that follows is.
- `Cancelled` is a `SyncNote`, not a failure: muted colour, no red.

## Risks

- `taskkill` is a second process per cancel. Accepted.
- A cancelled Pull can leave a half-fetched state that Git handles itself; the reload shows what is there.
- An app exit does not end a running Git process (the threads die with the app; the child may continue). Not changed.
