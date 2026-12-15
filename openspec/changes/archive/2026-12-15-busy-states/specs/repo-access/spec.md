## MODIFIED Requirements

### Requirement: Commands never block the UI
The system SHALL run git commands off the UI thread. The UI SHALL stay responsive while a command runs. When a command that the user started takes 100 ms or more, the system SHALL show its name in the result line of the repository view, for example "Committing...", until the command ends. The system SHALL show nothing for a command that ends in less than 100 ms.

#### Scenario: Slow command
- **WHEN** a git command that the user started takes more than 100 ms
- **THEN** the UI keeps handling input and the result line shows the name of the command until it ends

#### Scenario: Fast command
- **WHEN** a git command that the user started ends in less than 100 ms
- **THEN** the result line shows no text for it