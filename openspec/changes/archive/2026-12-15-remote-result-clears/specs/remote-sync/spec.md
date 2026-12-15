## ADDED Requirements

### Requirement: The result line goes away with the next action
The system SHALL clear the result line of a remote command when the user starts another action that runs in the background: stage, unstage, discard, commit, checkout, create, rename or delete a branch. A new remote command SHALL replace the line with its own text.

#### Scenario: Stage after a fetch
- **WHEN** the line shows "Fetched" and the user stages a file
- **THEN** the line has no text

#### Scenario: A Git error stays until the next action
- **WHEN** a push fails and the user does nothing else
- **THEN** the error stays in the line
