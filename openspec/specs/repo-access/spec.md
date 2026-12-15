# repo-access Specification

## Purpose
Choose the git runner from the repository path, open a repository, and keep git commands off the UI thread.

## Requirements

### Requirement: Runner is chosen from the repository path
The system SHALL run every git command through one runner. The system SHALL choose the runner from the repository path. A Windows path SHALL use `git.exe`. A `\\wsl$\<distro>\...` or `\\wsl.localhost\<distro>\...` path SHALL use `wsl.exe -d <distro> --cd <linux-path> --exec git`.

#### Scenario: Windows path
- **WHEN** the user opens `C:\dev\repo`
- **THEN** the system runs `git.exe` with `C:\dev\repo` as the working directory

#### Scenario: WSL path
- **WHEN** the user opens `\\wsl$\Ubuntu\home\me\repo`
- **THEN** the system runs `wsl.exe -d Ubuntu --cd /home/me/repo --exec git`

#### Scenario: WSL localhost path
- **WHEN** the user opens `\\wsl.localhost\Ubuntu\home\me\repo`
- **THEN** the system selects the same runner as for the `\\wsl$` form

### Requirement: System never reimplements git
The system SHALL NOT link `libgit2` or `gix`. The system SHALL read repository data only from the output of the real `git` binary.

#### Scenario: Repository data comes from git output
- **WHEN** the system shows commits, status, or branches
- **THEN** each value comes from parsed output of a `git` command

### Requirement: User can open a repository
The system SHALL let the user open a repository from a folder path. The system SHALL open the repository in a tab, as described in the `repo-tabs` capability. The system SHALL reject a folder that is not a git work tree and SHALL show the reason in that tab.

#### Scenario: Valid repository
- **WHEN** the user picks a folder inside a git work tree
- **THEN** the system opens the repository at its top-level directory in a tab

#### Scenario: Not a repository
- **WHEN** the user picks a folder that is not in a git work tree
- **THEN** the system shows an error in the new tab and keeps the other tabs unchanged

#### Scenario: Missing git
- **WHEN** `git.exe` or `wsl.exe` cannot start
- **THEN** the system shows which program cannot start, and for `wsl.exe` the distro

### Requirement: Commands never block the UI
The system SHALL run git commands off the UI thread. The UI SHALL stay responsive while a command runs. When a command that the user started takes 100 ms or more, the system SHALL show its name in the result line of the repository view, for example "Committing...", until the command ends. The system SHALL show nothing for a command that ends in less than 100 ms. Fetch, pull, and push are the exception: their text shows at once (spec `remote-sync`).

#### Scenario: Slow command
- **WHEN** a git command that the user started takes 100 ms or more
- **THEN** the UI keeps handling input and the result line shows the name of the command until it ends

#### Scenario: Fast command
- **WHEN** a git command other than fetch, pull, or push ends in less than 100 ms
- **THEN** the result line shows no text for it

### Requirement: Errors of the WSL runner name the distro
The system SHALL name the WSL distro in the error of a command that fails because of WSL itself. When the distro does not exist, the error SHALL contain the distro name and the reason that `wsl.exe` gives. When the distro has no `git`, the error SHALL say that git is not installed in that distro. When `wsl.exe` cannot start, the error SHALL name the distro. These rules SHALL hold for every git command, except that the history stream names the distro only when `wsl.exe` cannot start. The system SHALL NOT change the error of a git command that git itself rejects.

#### Scenario: Unknown distro
- **WHEN** the user opens `\\wsl.localhost\NoSuch\home\me` and the distro `NoSuch` does not exist
- **THEN** the error of the tab contains `NoSuch` and the reason of `wsl.exe`, and it is not empty

#### Scenario: No git in the distro
- **WHEN** the distro `Ubuntu` has no `git`
- **THEN** the error says that git is not installed in the WSL distro "Ubuntu"

#### Scenario: Git rejects the command
- **WHEN** the folder in a distro is not a repository
- **THEN** the error is the message of git, as before
