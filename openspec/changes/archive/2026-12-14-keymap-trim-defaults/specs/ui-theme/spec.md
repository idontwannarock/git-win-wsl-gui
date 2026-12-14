## MODIFIED Requirements

### Requirement: Keyboard access
Every action in v1 SHALL be reachable by keyboard: it has an action in the keymap, and the user can give it a key. The focused element SHALL show a visible focus ring in the accent color. The Tab order SHALL follow the visual order. Only the frequent actions SHALL have a default key. Of the actions that a right-click menu offers, these have a default key on the list that holds the row: in the branch list `Enter` (checkout), `Delete` (delete), and `F2` (rename), and in the Unstaged list `Delete` (discard, after the question). The other menu actions (new branch, create branch here, discard all, remove untracked, discard hunk, discard lines) have no default key.

#### Scenario: Stage by keyboard
- **WHEN** focus is on a file row and the user presses Space
- **THEN** the file is staged or unstaged

#### Scenario: Branch actions by keyboard
- **WHEN** focus is on the branch list with a branch selected and the user presses `Enter`, `Delete`, or `F2`
- **THEN** the branch is checked out, the delete confirmation opens, or the rename box opens

#### Scenario: Discard by keyboard
- **WHEN** focus is on the Unstaged list with a discardable file selected and the user presses `Delete`
- **THEN** the discard question opens
