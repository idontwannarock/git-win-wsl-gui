## ADDED Requirements

### Requirement: Merge branch
The system SHALL let the user merge a local or a remote branch into the current branch, with the item `Merge into current branch` in the right-click menu of a branch row. The item SHALL open a box in the branch panel with the title "Merge `<branch>` into `<current>`?", the check box "Always create a merge commit" (off at the start), and the buttons `Merge` and `Cancel`. On `Merge`, the system SHALL check that the current branch is still `<current>`, and SHALL run `git merge --no-edit`, with `--no-ff` when the check box is on, and SHALL NOT open an editor. The item SHALL be disabled for the current branch, when HEAD is not on a branch, while another command runs, and while a merge, rebase, cherry-pick, or revert is stopped. The box SHALL close when the branch no longer exists or the current branch changes.

#### Scenario: Merge a branch that is ahead
- **WHEN** the current branch `main` has no commit that `topic` lacks, and the user merges `topic` with the check box off
- **THEN** `main` moves to the commit of `topic`, no merge commit is made, and the graph shows it

#### Scenario: Always create a merge commit
- **WHEN** the user merges the same `topic` with the check box on
- **THEN** `main` gets a merge commit with the message "Merge branch 'topic'"

#### Scenario: Remote branch
- **WHEN** the user chooses the item on `origin/topic`
- **THEN** the box asks "Merge origin/topic into main?", and `Merge` merges that remote branch as the last fetch saw it

#### Scenario: A tag with the same name
- **WHEN** a tag `topic` and a branch `topic` exist and the user merges the branch
- **THEN** the commits of the branch are merged, not those of the tag

#### Scenario: Conflict
- **WHEN** the merge stops on a conflict
- **THEN** the Changes tab opens and shows the stopped merge with the number of conflicts, no error shows, and the keyboard focus does not move to a list of that tab

#### Scenario: Nothing to merge
- **WHEN** the current branch already has every commit of the branch
- **THEN** nothing changes and the result line says "Nothing to merge: main already has every commit of topic"

#### Scenario: Merge refused
- **WHEN** the merge would overwrite a changed or untracked file
- **THEN** the system shows the Git error text in the branch panel and no file and no branch changes

#### Scenario: The current branch changed outside the app
- **WHEN** the box asks "Merge topic into main?", the user switches to another branch in a terminal, and presses `Merge` before the app shows that
- **THEN** nothing is merged and the branch panel says that `main` is no longer the current branch

#### Scenario: Cancel
- **WHEN** the user presses `Cancel`, or selects another branch
- **THEN** nothing is merged and the box closes

#### Scenario: Not possible now
- **WHEN** the row is the current branch, HEAD is not on a branch, a command runs, or an operation is stopped
- **THEN** the item is disabled
