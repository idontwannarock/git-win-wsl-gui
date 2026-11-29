## ADDED Requirements

### Requirement: Discard a hunk
The system SHALL let the user discard one hunk of the diff of an unstaged modified or deleted file with the item `Discard this hunk` in the right-click menu of the diff. The hunk SHALL be the one that holds the line under the pointer. The system SHALL ask for confirmation before it discards. The system SHALL reverse only that hunk in the work tree and SHALL keep the other hunks and the staged changes. The system SHALL disable the item while a command runs, when the pointer is on no hunk line, and when the diff is a staged diff, an untracked file, or a binary file. The diff of a commit has no such item. When Git refuses the patch, the system SHALL show the git error and SHALL NOT change the file.

#### Scenario: Discard one hunk
- **WHEN** an unstaged file has two separate changes, the user right-clicks a line of the first change, chooses `Discard this hunk`, and confirms
- **THEN** the first change is gone from the file, the second change stays, and the file stays in the unstaged group

#### Scenario: Discard the only hunk
- **WHEN** the file has one change and the user discards its hunk
- **THEN** the file has the content of the index and leaves the unstaged group

#### Scenario: Staged changes stay
- **WHEN** a file has staged changes and an unstaged hunk, and the user discards that hunk
- **THEN** the staged changes are unchanged

#### Scenario: Cancel
- **WHEN** the user chooses `Discard this hunk` and then presses `Cancel`
- **THEN** the file is unchanged and the question disappears

#### Scenario: No hunk under the pointer
- **WHEN** the pointer is not on a line of a hunk
- **THEN** the item `Discard this hunk` is disabled

#### Scenario: Not an unstaged diff
- **WHEN** the shown diff is of a staged file, an untracked file, or a binary file
- **THEN** the item `Discard this hunk` is disabled

#### Scenario: The file changed after the diff was drawn
- **WHEN** the file changed so that the hunk no longer fits, and the user confirms
- **THEN** the system shows the git error text and the file is unchanged

### Requirement: Failed index action stays visible
The system SHALL show the git error text of a failed stage, unstage, discard, or hunk discard, and SHALL keep it visible until the next such action ends. A refresh of the file lists SHALL NOT remove it.

#### Scenario: Error survives the refresh
- **WHEN** a stage, unstage, discard, or hunk discard fails, and the system reloads the file lists
- **THEN** the git error text is still shown

#### Scenario: Next action replaces it
- **WHEN** the next stage, unstage, discard, or hunk discard ends
- **THEN** the old error text is replaced by its error text, or removed if it succeeded
