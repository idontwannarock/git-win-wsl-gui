## MODIFIED Requirements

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
