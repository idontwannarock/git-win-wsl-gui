## ADDED Requirements

### Requirement: Rename branch
The system SHALL let the user rename a local branch, the current branch included. The right-click menu of a local branch row SHALL have the item `Rename`. A remote branch row SHALL NOT have it. `Rename` SHALL open a box in the branch panel with the title "Rename `<name>`", an input that holds the old name, and the buttons `Rename` and `Cancel`. On `Rename`, the system SHALL run `git branch -m -- <old> <new>` with the trimmed new name. `Rename` SHALL be disabled when the trimmed input is empty, and while another branch command, Fetch, Pull, or Push runs. The system SHALL NOT overwrite a branch that exists, and SHALL NOT change the remote branch or the upstream setting of the branch.

#### Scenario: Rename a branch
- **WHEN** the user right-clicks local branch `topic`, chooses `Rename`, types `topic2` over the old name, and presses `Rename`
- **THEN** branch `topic2` exists, `topic` is gone, the box closes, and the branch list and the graph show `topic2`

#### Scenario: Rename the current branch
- **WHEN** the user renames the current branch
- **THEN** HEAD is on the new name and the new name carries the current-branch mark

#### Scenario: Remote branch has no item
- **WHEN** the user right-clicks a remote branch row
- **THEN** the menu has no `Rename`

#### Scenario: Empty name
- **WHEN** the input is empty or holds only spaces
- **THEN** `Rename` is disabled

#### Scenario: Name that exists or is not valid
- **WHEN** the user types a name of a branch that exists, or a name that Git rejects (for example `a b` or `-x`), and presses `Rename`
- **THEN** the system shows the Git error text, no branch changes, and the box stays open with the typed text

#### Scenario: Cancel
- **WHEN** the user presses `Cancel`, or selects another branch
- **THEN** no branch changes and the box closes

#### Scenario: One box at a time
- **WHEN** the rename box is open and the user opens the delete confirmation, or the reverse
- **THEN** the first box closes and only the second shows

#### Scenario: The branch goes away
- **WHEN** the rename box is open and a reload shows that the branch no longer exists
- **THEN** the box closes

#### Scenario: Remote and upstream stay
- **WHEN** the user renames `foo`, whose upstream is `origin/foo`
- **THEN** `origin/foo` still exists and the upstream of the renamed branch is still `origin/foo`
