## ADDED Requirements

### Requirement: A failed folder picker shows an error
The system SHALL show an error notification with the reason when the folder picker of the `+` button, of the `Open repository...` button, or of the open key fails. The system SHALL stay silent when the user cancels the picker.

#### Scenario: The picker fails
- **WHEN** the system cannot show the folder picker and reports an error
- **THEN** the system shows a notification that starts with "Cannot choose a folder:" and names the reason

#### Scenario: The user cancels
- **WHEN** the user presses `Esc` in the folder picker
- **THEN** no notification shows and the tabs stay as they are