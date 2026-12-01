## MODIFIED Requirements

### Requirement: Keyboard access
Every action in v1 SHALL be reachable by keyboard. The focused element SHALL show a visible focus ring in the accent color. The Tab order SHALL follow the visual order. Actions that a right-click menu offers SHALL also have a key on the list that holds the row: in the branch list `Enter` (checkout), `Delete` (delete), `F2` (rename), and `Insert` (new branch), and in the Unstaged list `Delete` (discard, after the question).

#### Scenario: Stage by keyboard
- **WHEN** focus is on a file row and the user presses Space
- **THEN** the file is staged or unstaged

#### Scenario: Branch actions by keyboard
- **WHEN** focus is on the branch list with a branch selected and the user presses `Enter`, `Delete`, `F2`, or `Insert`
- **THEN** the branch is checked out, the delete confirmation opens, the rename box opens, or the create box opens

#### Scenario: Discard by keyboard
- **WHEN** focus is on the Unstaged list with a discardable file selected and the user presses `Delete`
- **THEN** the discard question opens
