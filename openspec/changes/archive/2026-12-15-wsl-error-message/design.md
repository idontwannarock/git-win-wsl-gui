## Context

`wsl.exe -d NoSuch --exec git ...` ends with exit code -1, an empty stderr, and a UTF-16LE message on stdout (localized, with a line `Error code: Wsl/Service/WSL_E_DISTRO_NOT_FOUND`). A distro without git ends with exit code 1 and a stderr line `<3>WSL (...) ERROR: CreateProcessCommon:881: execvpe(git) failed: No such file or directory`. Both were observed on this machine.

## Decisions

- One place: `RepoLocation::run` and `run_with_input` pass the result of a WSL runner through `name_distro`. A WSL failure becomes a `GitOutput` with the message in stderr and an empty stdout, so every caller that shows stderr (`run_checked`, `locate_repository`) shows the new message without a change.
- `wsl_failure` is a pure function of the distro and the output, so tests need no WSL (principle: boundary-discipline: normalize the output of the outside program at the boundary).
- Detection of a WSL error: a non-zero exit, an empty stderr, an even-length stdout whose UTF-16LE text contains `Wsl/` (the error code line is not localized). The first non-empty line of the text is the reason, shown as WSL wrote it (localized).
- Detection of a missing git: the stderr contains `execvpe(git) failed`.
- Git's own failures (stderr with `fatal:`, a `git diff` exit 1 with stdout) never match, and tests pin this.
- `RunError::Spawn` has a `distro: Option<String>` that `Display` shows: `cannot start wsl.exe (for the WSL distro "X"): ...`. `name_distro` sets it; the history stream sets it from `RepoLocation::distro()`.
- Fetch, pull, and push (`run_network`) go through `name_distro` too, so a distro that vanishes after the open shows the named error.
- The history stream does not rewrite a WSL failure after the start, because its stdout is the log. The open path shows the error of `locate_repository` first, so this gap shows only when the distro dies while the stream runs (follow-up 8.46).
- One integration test runs a real unknown distro when `wsl.exe` exists; it returns early otherwise, like the other WSL tests.

## Risks

- A future WSL version may change the marker or the relay line. Then the old raw output shows again; nothing breaks.
- A user whose Windows has no `wsl.exe` and who opens a WSL path gets the spawn error with the distro; no tab can have a WSL path then in practice.