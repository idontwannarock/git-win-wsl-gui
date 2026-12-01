# branches Specification

## Purpose
List local and remote branches, check one out, create a branch, rename a local branch, and delete a local or remote branch.
## Requirements
### Requirement: Branch list
The system SHALL list local branches and remote branches in a side panel. The current branch SHALL be marked.

#### Scenario: List
- **WHEN** a repository is open
- **THEN** the panel shows local branches and remote branches, with the current branch marked

### Requirement: Checkout
The system SHALL let the user check out a local branch by double-click or by a menu action. The system SHALL check out a remote branch by creating a tracking local branch.

#### Scenario: Checkout a local branch
- **WHEN** the user checks out a local branch and the work tree is clean
- **THEN** HEAD moves to that branch and the graph and status update

#### Scenario: Checkout fails
- **WHEN** git refuses the checkout (for example, local changes would be overwritten)
- **THEN** the system shows the git error text and HEAD does not change

#### Scenario: Remote branch
- **WHEN** the user checks out `origin/feature`
- **THEN** the system creates local `feature` that tracks `origin/feature` and checks it out

### Requirement: Create branch
The system SHALL let the user create a local branch from a name typed in the branch panel. The new branch SHALL start at the start point that the user chose, or at the current commit when none is chosen, and SHALL be checked out. The user SHALL choose a start point with the item `Create branch here` in the right-click menu of a commit row or of a branch row. The system SHALL NOT create a branch when the name is empty, or when Git refuses the name or the start point.

#### Scenario: Create
- **WHEN** the user types `topic` and presses `Create`
- **THEN** branch `topic` exists at the current commit, HEAD is on `topic`, the name field is empty, and the graph, branch list, and status update

#### Scenario: Work-tree changes stay
- **WHEN** the work tree has changes and the user creates a branch
- **THEN** the changes are still in the work tree on the new branch

#### Scenario: Empty name
- **WHEN** the name field is empty or holds only spaces
- **THEN** `Create` is disabled

#### Scenario: Create fails
- **WHEN** Git refuses the name (the branch exists, or the name is not valid)
- **THEN** the system shows the git error text, no branch is created, and HEAD does not change

#### Scenario: Name that looks like an option
- **WHEN** the user types `-x`
- **THEN** the system shows an error and runs no branch command with that name as an option

#### Scenario: Start at a commit
- **WHEN** the user right-clicks a commit row, chooses `Create branch here`, types `topic`, and presses `Create`
- **THEN** the branch panel showed "Start: `<short commit id>`" before the press, branch `topic` exists at that commit, and HEAD is on `topic`

#### Scenario: Start at a branch
- **WHEN** the user right-clicks a local or remote branch row, chooses `Create branch here`, types `topic`, and presses `Create`
- **THEN** branch `topic` exists at the commit of that branch, and HEAD is on `topic`

#### Scenario: Clear the start point
- **WHEN** a start point is set and the user presses its clear button
- **THEN** the "Start:" line disappears and `Create` starts at the current commit

#### Scenario: Start point after create
- **WHEN** a create with a start point succeeds
- **THEN** the "Start:" line disappears
- **WHEN** a create with a start point fails
- **THEN** the "Start:" line stays

#### Scenario: Newer start point stays
- **WHEN** the user chooses another start point while a create runs, and the create succeeds
- **THEN** the new start point stays, because only the start point that the create used is cleared

#### Scenario: No tracking
- **WHEN** the user creates a branch at a remote branch
- **THEN** the new branch has no upstream, and a later `Push` sets it with `--set-upstream origin HEAD`

#### Scenario: Branch name that looks like an option
- **WHEN** the user chooses `Create branch here` on a branch whose name begins with `-`
- **THEN** the new branch starts at that branch, and Git reads the name as a branch and not as an option

### Requirement: Delete branch
The system SHALL let the user delete a selected local branch that is not the current branch, or a selected remote branch. The system SHALL ask for confirmation before it deletes.

For a local branch, the confirmation SHALL have a check box "Force (delete even if not merged)", off at the start. When the box is off, the system SHALL delete only a branch that Git considers fully merged. When the box is on, the system SHALL delete the branch even if it is not merged.

For a local branch that has a remote branch, the confirmation SHALL also have a check box "Also delete the remote branch `<remote>/<name>`", off at the start, and the label SHALL name that remote branch. The remote branch of a local branch is its upstream when the upstream is a remote branch that exists. Otherwise it is the remote branch with the same name: the only one, or the one on `origin` when several remotes have one. When there is none, the box SHALL be absent. When the branch name of that remote branch (the part after the remote name) is not the name of the local branch, the label SHALL be bold and the confirmation SHALL show the red line "Its name is not `<local name>`." under the box. When the box is on, the system SHALL delete the local branch first, and SHALL delete the remote branch only when the local delete succeeded.

For a remote branch, the confirmation SHALL say "Delete the remote branch `<remote>/<name>`?" and SHALL say that the delete changes the remote server. It SHALL have no force box. On confirm, the system SHALL run `git push <remote> --delete <name>`. The command SHALL NOT ask for a password at a terminal and SHALL show the message of Git when it fails.

#### Scenario: Delete a merged branch
- **WHEN** the user selects a merged local branch, presses `Delete`, and confirms with the box off
- **THEN** the branch is gone from the list and from the repository

#### Scenario: Cancel
- **WHEN** the user presses `Delete` and then `Cancel`, or selects another branch
- **THEN** no branch is deleted and the confirmation disappears

#### Scenario: Not deletable
- **WHEN** the selection is the current branch, a tag, or nothing
- **THEN** `Delete` is disabled

#### Scenario: Unmerged branch, box off
- **WHEN** the user confirms the delete of a branch that is not fully merged with the box off
- **THEN** the system shows the git error text, the branch stays, and the confirmation stays open with the box off

#### Scenario: Force delete
- **WHEN** the user ticks the box and confirms
- **THEN** the branch is gone from the list and from the repository, even if it was not merged

#### Scenario: Force delete fails
- **WHEN** Git refuses the delete with the box on
- **THEN** the system shows the git error text, the branch stays, and the confirmation disappears

#### Scenario: Remote box names the upstream
- **WHEN** the user selects local `topic` whose upstream is `origin/topic` and presses `Delete`
- **THEN** the confirmation shows the box "Also delete the remote branch `origin/topic`", off

#### Scenario: Remote box uses the same name
- **WHEN** local `topic` has no upstream and only `origin/topic` exists with that name
- **THEN** the box names `origin/topic`

#### Scenario: Another name is marked
- **WHEN** the user selects local `fix` whose upstream is `origin/main` and presses `Delete`
- **THEN** the box names `origin/main` in bold and the red line "Its name is not `fix`." shows under it
- **WHEN** the remote branch has the same name as the local branch
- **THEN** the box has no bold label and no red line

#### Scenario: Several remotes with the same name
- **WHEN** local `topic` has no upstream, and `origin/topic` and `backup/topic` exist
- **THEN** the box names `origin/topic`
- **WHEN** local `topic` has no upstream, and `backup/topic` and `mirror/topic` exist
- **THEN** the box is absent

#### Scenario: No remote branch
- **WHEN** the local branch has no upstream and no remote branch has its name, or its upstream is a local branch
- **THEN** the confirmation has no box for the remote branch

#### Scenario: Delete both
- **WHEN** the user ticks "Also delete the remote branch" and confirms, and the local delete works
- **THEN** the local branch is gone, the branch is gone from the remote repository, and `origin/topic` is gone from the list

#### Scenario: Local delete refused, remote stays
- **WHEN** the user ticks "Also delete the remote branch" with `Force` off, and the branch is not merged
- **THEN** Git refuses the local delete, the remote branch is not deleted, and the confirmation stays open with both boxes off

#### Scenario: Remote delete fails after the local delete
- **WHEN** the local delete works and the remote delete fails (for example the remote refuses or is not reachable)
- **THEN** the system shows the message of Git, the local branch is gone, and the remote branch stays in the list

#### Scenario: Delete a remote branch
- **WHEN** the user selects `origin/topic`, presses `Delete`, and confirms
- **THEN** the branch is gone from the remote repository and from the list, and local branches do not change

#### Scenario: Remote branch with a slash
- **WHEN** the user deletes `origin/feature/x`
- **THEN** the system runs the push against remote `origin` for branch `feature/x`

#### Scenario: Remote delete fails
- **WHEN** Git refuses the remote delete (the remote refuses, or there is no network)
- **THEN** the system shows the message of Git and the list does not change

#### Scenario: Branch already gone on the remote
- **WHEN** the user deletes a remote branch that someone else already deleted on the remote
- **THEN** the delete succeeds and the stale remote branch disappears from the list

#### Scenario: A tag with the same name
- **WHEN** the remote has a tag with the same name as the deleted branch
- **THEN** the tag stays, because the system names the branch as `refs/heads/<name>`

#### Scenario: Busy
- **WHEN** a Fetch, Pull, Push, or another action runs
- **THEN** `Delete` and the confirmation do not start another command until it ends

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

