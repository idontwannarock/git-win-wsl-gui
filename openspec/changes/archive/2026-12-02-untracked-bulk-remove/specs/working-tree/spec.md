## ADDED Requirements

### Requirement: Remove all untracked files
The system SHALL let the user delete all untracked files with one item `Remove all untracked files` in the right-click menu of the Unstaged group header. The system SHALL ask for confirmation, and the question SHALL show the number of untracked files. The system SHALL delete only the untracked files that the Unstaged list shows. The system SHALL keep tracked files, staged changes, ignored files, and empty folders. The confirm button of the question SHALL read `Remove`. The system SHALL disable the item while a command runs and when the Unstaged list has no untracked file. The system SHALL keep a folder that holds another Git repository and SHALL NOT count it. When Git fails, the system SHALL show the git error.

#### Scenario: Remove all
- **WHEN** the work tree has 2 untracked files and a modified tracked file, the user right-clicks the Unstaged header, chooses `Remove all untracked files`, and confirms
- **THEN** both untracked files are gone from the disk and from the Unstaged list, and the modified file is unchanged

#### Scenario: The question shows the count
- **WHEN** the Unstaged list has 3 untracked files and the user chooses `Remove all untracked files`
- **THEN** the question reads "Remove 3 untracked files?"

#### Scenario: Ignored files stay
- **WHEN** the work tree has an untracked file and an ignored file, and the user removes all untracked files
- **THEN** the untracked file is gone and the ignored file is still on the disk

#### Scenario: Staged and tracked files stay
- **WHEN** the work tree has a staged new file, a modified tracked file, and an untracked file, and the user removes all untracked files
- **THEN** only the untracked file is gone

#### Scenario: The button names the action
- **WHEN** the question "Remove 3 untracked files?" shows
- **THEN** the confirm button reads `Remove`, not `Discard`

#### Scenario: Cancel
- **WHEN** the user chooses `Remove all untracked files` and then presses `Cancel`
- **THEN** no file changes and the question disappears

#### Scenario: Nothing to remove
- **WHEN** the Unstaged list has no untracked file, or a command runs
- **THEN** the item `Remove all untracked files` is disabled
