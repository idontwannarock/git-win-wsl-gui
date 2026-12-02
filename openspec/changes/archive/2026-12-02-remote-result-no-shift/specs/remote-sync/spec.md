## ADDED Requirements

### Requirement: Stable layout of the result line
The system SHALL show the result line of a remote command ("Fetching...", "Fetched", "Pulled", "Pushed", or a Git error) below the main area of the repository view. The line SHALL always have the height of one line, also when it has no text. A one-line result SHALL NOT move the toolbar, the branch list, the file lists, the diff, or the commit box.

#### Scenario: A short result moves nothing
- **WHEN** the user presses `Fetch` and the command ends with "Fetched"
- **THEN** every element above the line stays at the same place; only the text of the line and the state of the buttons change

#### Scenario: A Git error
- **WHEN** a remote command fails with a message of several lines
- **THEN** the line shows the whole message in the error color, grows up to 120 px, and scrolls above that
