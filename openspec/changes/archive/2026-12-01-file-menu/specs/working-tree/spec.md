## MODIFIED Requirements

### Requirement: Stage and unstage by file
The system SHALL let the user stage and unstage a whole file, with the key `Space` on the focused file list or with the items `Stage` and `Unstage` in the right-click menu of a file row. The items SHALL be grey while a command runs. The system SHALL NOT offer hunk or line staging in v1.

#### Scenario: Stage a file
- **WHEN** the user stages an unstaged file
- **THEN** the file moves to the staged group

#### Scenario: Unstage a file
- **WHEN** the user unstages a staged file
- **THEN** the file moves to the unstaged group

#### Scenario: Stage from the menu
- **WHEN** the user right-clicks an unstaged file, also one that is not selected, and chooses `Stage`
- **THEN** that file moves to the staged group

#### Scenario: Unstage from the menu
- **WHEN** the user right-clicks a staged file and chooses `Unstage`
- **THEN** that file moves to the unstaged group

#### Scenario: Stage all
- **WHEN** the user chooses "Stage all"
- **THEN** every unstaged file becomes staged

### Requirement: Discard file changes
The system SHALL let the user discard the work-tree changes of one unstaged file, with the item `Discard` in the right-click menu of its row, or with the key `Delete` when the Unstaged list has focus and the file is selected. The system SHALL show no resident `Discard` button. The system SHALL ask for confirmation before it discards. The system SHALL keep the staged changes of that file. The system SHALL NOT offer discard for a staged file, a conflicted file, or an unstaged file with an added, renamed, or copied state.

#### Scenario: Discard a modified file
- **WHEN** the user chooses `Discard` on a modified unstaged file and confirms
- **THEN** the file has the content of the index, and it leaves the unstaged group

#### Scenario: Discard a deleted file
- **WHEN** the user discards a file that was deleted in the work tree
- **THEN** the file is back on disk

#### Scenario: Discard an untracked file
- **WHEN** the user discards an untracked file
- **THEN** the file is removed from disk and leaves the unstaged group

#### Scenario: Staged changes stay
- **WHEN** a file has staged changes and more unstaged changes, and the user discards the unstaged changes
- **THEN** the file stays in the staged group with its staged content

#### Scenario: Discard by key
- **WHEN** the Unstaged list has focus, a discardable file is selected, and the user presses `Delete`
- **THEN** the same question as from the menu shows, and nothing is discarded before the user confirms

#### Scenario: Busy
- **WHEN** a command runs
- **THEN** the item `Discard` is grey and the key `Delete` does nothing

#### Scenario: Cancel
- **WHEN** the user chooses `Discard` and then presses `Cancel`, or selects another file
- **THEN** the file is unchanged and the confirmation disappears

#### Scenario: Not discardable
- **WHEN** the user right-clicks a conflicted file in the Unstaged list
- **THEN** the item `Discard` is grey
- **WHEN** the user right-clicks a staged file
- **THEN** the menu has only `Unstage`
- **WHEN** the user presses `Delete` with a staged file, a conflicted file, or nothing selected
- **THEN** nothing happens
