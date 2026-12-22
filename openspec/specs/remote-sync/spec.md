# remote-sync Specification

## Purpose
Fetch, pull, and push from the UI, with a busy state and no terminal prompt.

## Requirements

### Requirement: Fetch
The system SHALL fetch every remote of the repository, and SHALL remove remote-tracking branches that no longer exist on the remote. After a successful fetch, the system SHALL reload the branch list and the history.

#### Scenario: A new commit on the remote
- **WHEN** the remote has a new commit and the user presses `Fetch`
- **THEN** the history shows the commit under its remote branch, and the working tree does not change

#### Scenario: A branch deleted on the remote
- **WHEN** a branch was deleted on the remote and the user presses `Fetch`
- **THEN** the branch list no longer shows its remote-tracking branch

### Requirement: Pull
The system SHALL update the current branch from its upstream only when the update is a fast-forward. When it is not a fast-forward, the system SHALL change no branch and no file, and SHALL show the message of Git.

#### Scenario: Fast-forward pull
- **WHEN** the upstream is ahead of the current branch and the user presses `Pull`
- **THEN** the current branch moves to the upstream commit, the working tree shows the new files, and the history reloads

#### Scenario: Diverged branches
- **WHEN** the current branch and its upstream both have new commits and the user presses `Pull`
- **THEN** the branch and the files stay as they were, and the app shows the message of Git

### Requirement: Push
The system SHALL push the current branch to its upstream. When the current branch has no upstream, the system SHALL count the remotes of the repository. With no remote, the system SHALL run no push and SHALL say that the repository has no remote. With one remote, the system SHALL push the branch to it and SHALL set that remote branch as its upstream. With two or more remotes, the system SHALL show the remotes in a list, `origin` first and the others sorted by name, with a `Cancel` button, and SHALL push the branch to the remote that the user picks and set that remote branch as its upstream. Any other action, and a reload of the history, SHALL close the list. When the remote refuses the push, the system SHALL show the message of Git.

#### Scenario: Push to the upstream
- **WHEN** the current branch is ahead of its upstream and the user presses `Push`
- **THEN** the remote branch moves to the current commit

#### Scenario: A branch with no upstream and one remote
- **WHEN** the current branch has no upstream, the repository has one remote, and the user presses `Push`
- **THEN** that remote gets the branch, and the branch tracks it

#### Scenario: A branch with no upstream and several remotes
- **WHEN** the current branch has no upstream, the repository has two remotes, and the user presses `Push`
- **THEN** the app lists both remotes with `origin` first and runs no push until the user picks one
- **AND** the picked remote gets the branch, and the branch tracks it

#### Scenario: The remotes are ordered
- **WHEN** the repository has the remotes `zeta`, `beta`, and `origin` and the user presses `Push` on a branch with no upstream
- **THEN** the list shows `origin`, `beta`, `zeta` in this order

#### Scenario: Another action closes the list
- **WHEN** the list of remotes is shown and the user presses `Fetch`, or a branch changes outside the app
- **THEN** the list closes and no push runs

#### Scenario: The user cancels the choice
- **WHEN** the list of remotes is shown and the user presses `Cancel`
- **THEN** the list closes and no push runs

#### Scenario: A repository with no remote
- **WHEN** the repository has no remote and the user presses `Push` on a branch with no upstream
- **THEN** the app says that the repository has no remote, and runs no push

#### Scenario: The remote refuses
- **WHEN** the remote has commits that the current branch lacks and the user presses `Push`
- **THEN** the remote does not change, and the app shows the message of Git

### Requirement: Ahead and behind counts
The system SHALL show the number of commits the current branch is behind its upstream on the `Pull` button, and the number of commits it is ahead on the `Push` button. When a number is 0, or the branch has no upstream, the button shows no number.

#### Scenario: Ahead and behind
- **WHEN** the current branch is 2 commits ahead and 1 commit behind its upstream
- **THEN** the buttons read `Pull ↓1` and `Push ↑2`

#### Scenario: No upstream
- **WHEN** the current branch has no upstream
- **THEN** the buttons read `Pull` and `Push`

### Requirement: Remote commands show a busy state and never wait at a terminal
While a remote command runs, the system SHALL disable the two remote buttons that do not run it, SHALL show which command runs, and SHALL NOT start staging, commit, or checkout. The button of the running command SHALL read `Cancel` and SHALL stay enabled. The system SHALL NOT let a remote command wait for input at a terminal. When Git needs a password it cannot get, the command SHALL fail and the app SHALL show the message of Git.

#### Scenario: A command runs
- **WHEN** the user presses `Fetch` and the remote answers slowly
- **THEN** the `Pull` and `Push` buttons are disabled, the `Fetch` button reads `Cancel`, a label shows that a fetch runs, and the window stays responsive

#### Scenario: A password is missing
- **WHEN** a remote needs a password and no credential helper can supply it
- **THEN** the command ends within a few seconds, and the app shows the message of Git

### Requirement: Stable layout of the result line
The system SHALL show the result line of a remote command ("Fetching...", "Fetched", "Pulled", "Pushed", or a Git error) below the main area of the repository view. The line SHALL always have the height of one line, also when it has no text. The line SHALL also show the name of any other command that runs for 100 ms or more (spec `repo-access`). A one-line result SHALL NOT move the toolbar, the branch list, the file lists, the diff, or the commit box.

#### Scenario: A short result moves nothing
- **WHEN** the user presses `Fetch` and the command ends with "Fetched"
- **THEN** every element above the line stays at the same place; only the text of the line and the state of the buttons change

#### Scenario: A Git error
- **WHEN** a remote command fails with a message of several lines
- **THEN** the line shows the whole message in the error color, grows up to 120 px, and scrolls above that

### Requirement: The result line goes away with the next action
The system SHALL clear the result line of a remote command when the user starts another action that runs in the background, for example stage, unstage, discard, commit, checkout, or a branch command. A new remote command SHALL replace the line with its own text.

#### Scenario: Stage after a fetch
- **WHEN** the line shows "Fetched" and the user stages a file
- **THEN** the line has no text

#### Scenario: A Git error stays until the next action
- **WHEN** a push fails and the user does nothing else
- **THEN** the error stays in the line

### Requirement: A running remote command can be cancelled
The system SHALL end a running Fetch, Pull, or Push, with the processes that it started, when the user presses its `Cancel` button, and SHALL show `Cancelled` in the result line. The system SHALL end a running remote command when its tab closes. A cancel that comes after the command ended SHALL NOT change the result. After a cancelled Fetch or Pull the system SHALL reload the history and the branch list.

#### Scenario: The user cancels a fetch
- **WHEN** a fetch waits for a remote that does not answer and the user presses `Cancel`
- **THEN** the Git process ends, the result line shows `Cancelled`, and all three buttons work again

#### Scenario: A cancelled fetch reloads
- **WHEN** the user cancels a fetch
- **THEN** the history and the branch list reload

#### Scenario: The tab closes
- **WHEN** a fetch runs and the user closes its tab
- **THEN** the Git process ends

#### Scenario: The command ended first
- **WHEN** the command ends on its own just before the user presses `Cancel`
- **THEN** the result line shows the result of the command
