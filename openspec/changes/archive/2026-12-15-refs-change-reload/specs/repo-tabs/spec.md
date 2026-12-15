## ADDED Requirements

### Requirement: The graph follows refs that change outside the app
The system SHALL compare the refs of the active tab with the refs that the graph shows, at each periodic refresh and when a tab becomes active. When they differ, the system SHALL reload the history and the branch list within two refresh periods. The system SHALL NOT start the comparison while a command that the user started runs, and SHALL NOT start a second comparison while a comparison or a reload runs. The rule "Only the active tab runs git in the background" holds for the comparison.

#### Scenario: A branch is created in a terminal
- **WHEN** a repository is open in the active tab and the user runs `git branch outside` in a terminal
- **THEN** the branch list shows `outside` within two refresh periods (4 s), without an action in the app

#### Scenario: HEAD moves in a terminal
- **WHEN** the user makes a commit in a terminal
- **THEN** the graph shows the new commit within two refresh periods (4 s)

#### Scenario: Nothing changed
- **WHEN** no ref changes for a minute
- **THEN** the system does not reload the history

#### Scenario: A command runs
- **WHEN** a ref changes outside the app while a command that the user started runs
- **THEN** the system starts the comparison after the command has ended, at the next refresh
