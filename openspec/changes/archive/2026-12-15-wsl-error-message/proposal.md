## Why

When the WSL distro of a repository does not exist, `wsl.exe` writes its error to stdout in UTF-16LE and nothing to stderr, so the UI shows an empty error (follow-ups 8.14). When `git` is missing in the distro, the message is a raw `execvpe(git) failed` line from the WSL relay, and a missing `wsl.exe` names no distro (follow-ups 8.4). The spec scenario "Missing git" already asks the system to show which binary or distro is missing.

## What Changes

- A WSL command that fails because of WSL itself returns a message that names the distro: `the WSL distro "X" cannot run git: <reason of wsl.exe>` for an unknown distro, and `git is not installed in the WSL distro "X"` for a distro without git.
- A `wsl.exe` that cannot start names the distro in the error.
- Errors of git itself are not changed.

## Capabilities

### Modified Capabilities
- `repo-access`: new requirement "Errors of the WSL runner name the distro"; the scenario "Missing git" of "User can open a repository" is reworded to the programs that cannot start.

## Impact

- `crates/gitcore/src/exec.rs`: `RunError::Spawn` has a `distro` field; `RepoLocation::run`, `run_with_input` (through `name_distro`), `wsl_failure`, tests.
- `crates/gitcore/src/remote.rs`: `run_network` goes through `name_distro`. `crates/gitcore/src/stream.rs` and `runner.rs`: the spawn error of the history stream names the distro.
- `openspec/follow-ups.md`: 8.4 and 8.14 done.
- Not covered: after a successful start, the history stream does not rewrite a failure of WSL itself (its stdout is the log). Recorded as follow-up 8.46.