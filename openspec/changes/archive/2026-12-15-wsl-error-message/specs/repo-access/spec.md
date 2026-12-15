## ADDED Requirements

### Requirement: Errors of the WSL runner name the distro
The system SHALL name the WSL distro in the error of a command that fails because of WSL itself. When the distro does not exist, the error SHALL contain the distro name and the reason that `wsl.exe` gives. When the distro has no `git`, the error SHALL say that git is not installed in that distro. When `wsl.exe` cannot start, the error SHALL name the distro. The system SHALL NOT change the error of a git command that git itself rejects.

#### Scenario: Unknown distro
- **WHEN** the user opens `\\wsl.localhost\NoSuch\home\me` and the distro `NoSuch` does not exist
- **THEN** the error of the tab contains `NoSuch` and the reason of `wsl.exe`, and it is not empty

#### Scenario: No git in the distro
- **WHEN** the distro `Ubuntu` has no `git`
- **THEN** the error says that git is not installed in the WSL distro "Ubuntu"

#### Scenario: Git rejects the command
- **WHEN** the folder in a distro is not a repository
- **THEN** the error is the message of git, as before