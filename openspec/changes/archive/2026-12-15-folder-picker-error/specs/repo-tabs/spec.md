## ADDED Requirements

### Requirement: A failed folder picker shows an error
The system SHALL show an error notification with the reason when the folder picker fails. The system SHALL stay silent when the user cancels the picker.

#### Scenario: The picker fails
- **WHEN** the system cannot show the folder picker and reports an error
- **THEN** the system shows a notification that starts with "Cannot choose a folder:" and names the reason

#### Scenario: The user cancels
- **WHEN** the user cancels the folder picker
- **THEN** no notification shows and the tabs stay as they are
