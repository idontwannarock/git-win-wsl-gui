## ADDED Requirements

### Requirement: The graph follows refs that change outside the app
The system SHALL compare the refs of the active tab with the refs that the graph shows, at each periodic refresh and when a tab becomes active. When they differ, the system SHALL reload the history and the branch list. The system SHALL NOT run the comparison while a command that the user started runs, and SHALL NOT start a second comparison or reload while one runs. A background tab SHALL NOT run the comparison.

#### Scenario: A branch is created in a terminal
- **WHEN** a repository is open in the active tab and the user runs `git branch outside` in a terminal
- **THEN** the branch list shows `outside` within a few seconds, without an action in the app

#### Scenario: HEAD moves in a terminal
- **WHEN** the user makes a commit in a terminal
- **THEN** the graph shows the new commit within a few seconds

#### Scenario: Nothing changed
- **WHEN** no ref changes for a minute
- **THEN** the graph is not reloaded and keeps its scroll position
