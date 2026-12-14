## MODIFIED Requirements

### Requirement: Create branch
The system SHALL let the user create a local branch with a box in the branch panel. The user SHALL open the box with the item `New branch` in the right-click menu of the branch panel (the header "Branches" or the empty part under the rows), with the key of the action `branch.create` when the branch list has focus (the action has no default key), or with the item `Create branch here` in the right-click menu of a commit row or of a branch row. The box SHALL have the title "New branch", the line "Start: `<place>`" (the short commit id, or the branch name) or "Start: the current commit" when no place was chosen, an input, and the buttons `Create` and `Cancel`. The new branch SHALL start at that place and SHALL be checked out. The system SHALL NOT create a branch when the trimmed name is empty, or when Git refuses the name or the start point. When no box is open, the branch panel SHALL show no name input and no `Create` button. The items and keys that open a box SHALL do nothing while a command runs, and the item `New branch` SHALL be grey.

#### Scenario: Create
- **WHEN** the user right-clicks the branch panel, chooses `New branch`, types `topic`, and presses `Create`
- **THEN** branch `topic` exists at the current commit, HEAD is on `topic`, the box closes, and the graph, branch list, and status update

#### Scenario: Nothing resident
- **WHEN** no box is open
- **THEN** the branch panel shows the header, the list, and no input and no button

#### Scenario: Create by key
- **WHEN** the user gave `branch.create` a key, the branch list has focus, and the user presses that key
- **THEN** the create box opens with "Start: the current commit"

#### Scenario: No default key
- **WHEN** the user has no `keymap.txt` and presses `Insert` in the branch list
- **THEN** no box opens

#### Scenario: Work-tree changes stay
- **WHEN** the work tree has changes and the user creates a branch
- **THEN** the changes are still in the work tree on the new branch

#### Scenario: Empty name
- **WHEN** the input is empty or holds only spaces
- **THEN** `Create` is disabled

#### Scenario: Create fails
- **WHEN** Git refuses the name (the branch exists, or the name is not valid)
- **THEN** the system shows the git error text, no branch is created, HEAD does not change, and the box stays open with the typed name and the start

#### Scenario: Name that looks like an option
- **WHEN** the user types `-x`
- **THEN** the system shows an error and runs no branch command with that name as an option

#### Scenario: Start at a commit
- **WHEN** the user right-clicks a commit row, chooses `Create branch here`, types `topic`, and presses `Create`
- **THEN** the box showed "Start: `<short commit id>`" before the press, branch `topic` exists at that commit, and HEAD is on `topic`

#### Scenario: Start at a branch
- **WHEN** the user right-clicks a local or remote branch row, chooses `Create branch here`, types `topic`, and presses `Create`
- **THEN** branch `topic` exists at the commit of that branch, and HEAD is on `topic`

#### Scenario: Cancel
- **WHEN** the user presses `Cancel`, or selects a branch
- **THEN** no branch is created and the box closes

#### Scenario: Another box stays
- **WHEN** the user opens a create box at another place while a create runs, and the first create succeeds
- **THEN** the other box stays open, because a finished create closes only its own box

#### Scenario: No tracking
- **WHEN** the user creates a branch at a remote branch
- **THEN** the new branch has no upstream, and a later `Push` sets it with `--set-upstream origin HEAD`

#### Scenario: Branch name that looks like an option
- **WHEN** the user chooses `Create branch here` on a branch whose name begins with `-`
- **THEN** the new branch starts at that branch, and Git reads the name as a branch and not as an option
