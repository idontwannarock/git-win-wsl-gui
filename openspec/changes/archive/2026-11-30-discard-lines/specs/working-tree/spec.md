## ADDED Requirements

### Requirement: Discard selected lines
The system SHALL let the user discard the selected lines of the diff of an unstaged modified or deleted file with the item `Discard selected lines` in the right-click menu of the diff. The user SHALL select lines with the diff itself. The selection MAY cross hunks. The system SHALL ask for confirmation before it discards. The system SHALL reverse only the selected added and removed lines in the work tree. It SHALL keep every other line, the staged changes, and the lines of the file mode. The system SHALL disable the item while a command runs, when no line is selected, when the selection holds no added or removed line, and when the diff is a staged diff, an untracked file, or a binary file. The diff of a commit has no such item. When Git refuses the patch, the system SHALL show the git error and SHALL NOT change the file.

#### Scenario: Discard some lines of one hunk
- **WHEN** an unstaged file has one hunk with three added lines, the user selects the second added line, chooses `Discard selected lines`, and confirms
- **THEN** that line is gone from the file, the other two added lines stay, and the file stays in the unstaged group

#### Scenario: A removed line comes back
- **WHEN** the user selects a removed line and discards the selection
- **THEN** that line is in the file again, and the other changes stay

#### Scenario: A selection crosses two hunks
- **WHEN** the selection holds an added line of the first hunk and an added line of the second hunk, and the user discards it
- **THEN** both lines are gone, and every other change stays

#### Scenario: Context lines are not discarded
- **WHEN** the selection holds context lines and one added line
- **THEN** only the added line is discarded

#### Scenario: Staged changes stay
- **WHEN** a file has staged changes and unstaged lines, and the user discards some unstaged lines
- **THEN** the staged changes are unchanged

#### Scenario: Cancel
- **WHEN** the user chooses `Discard selected lines` and then presses `Cancel`
- **THEN** the file is unchanged and the question disappears

#### Scenario: Nothing to discard in the selection
- **WHEN** no line is selected, or the selection holds only context lines
- **THEN** the item `Discard selected lines` is disabled

#### Scenario: Not an unstaged diff
- **WHEN** the shown diff is of a staged file, an untracked file, or a binary file
- **THEN** the item `Discard selected lines` is disabled

#### Scenario: The file changed after the diff was drawn
- **WHEN** the file changed so that the lines no longer fit, and the user confirms
- **THEN** the system shows the git error text and the file is unchanged
