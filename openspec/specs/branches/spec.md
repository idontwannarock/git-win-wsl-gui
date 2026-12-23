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
The system SHALL let the user check out a local branch by double-click, by the key `Enter` when the branch list has focus, or by the item `Checkout` in the right-click menu of its row. The system SHALL check out a remote branch the same ways, by creating a tracking local branch. The item `Checkout` SHALL be grey for the current branch and while a command runs.

#### Scenario: Checkout a local branch
- **WHEN** the user checks out a local branch and the work tree is clean
- **THEN** HEAD moves to that branch and the graph and status update

#### Scenario: Checkout fails
- **WHEN** git refuses the checkout (for example, local changes would be overwritten)
- **THEN** the system shows the git error text and HEAD does not change

#### Scenario: Remote branch
- **WHEN** the user checks out `origin/feature`
- **THEN** the system creates local `feature` that tracks `origin/feature` and checks it out

#### Scenario: Checkout from the menu
- **WHEN** the user right-clicks a branch that is not current and chooses `Checkout`
- **THEN** HEAD moves to that branch, as with a double-click

#### Scenario: The current branch
- **WHEN** the user right-clicks the current branch
- **THEN** the item `Checkout` is grey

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

### Requirement: Delete branch
The system SHALL let the user delete a local branch that is not the current branch, or a remote branch. The user SHALL start the delete with the item `Delete` in the right-click menu of the branch row, or with the key `Delete` when the branch list has focus and the row is selected. The system SHALL ask for confirmation before it deletes.

For a local branch, the confirmation SHALL have a check box "Force (delete even if not merged)", off at the start. When the box is off, the system SHALL delete only a branch that Git considers fully merged. When the box is on, the system SHALL delete the branch even if it is not merged.

For a local branch that has a remote branch, the confirmation SHALL also have a check box "Also delete the remote branch `<remote>/<name>`", off at the start, and the label SHALL name that remote branch. The remote branch of a local branch is its upstream when the upstream is a remote branch that exists. Otherwise it is the remote branch with the same name: the only one, or the one on `origin` when several remotes have one. When there is none, the box SHALL be absent. When the branch name of that remote branch (the part after the remote name) is not the name of the local branch, the label SHALL be bold and the confirmation SHALL show the red line "Its name is not `<local name>`." under the box. When the box is on, the system SHALL delete the local branch first, and SHALL delete the remote branch only when the local delete succeeded.

For a remote branch, the confirmation SHALL say "Delete the remote branch `<remote>/<name>`?" and SHALL say that the delete changes the remote server. It SHALL have no force box. On confirm, the system SHALL run `git push <remote> --delete <name>`. The command SHALL NOT ask for a password at a terminal and SHALL show the message of Git when it fails.

#### Scenario: Delete a merged branch
- **WHEN** the user chooses `Delete` on a merged local branch and confirms with the box off
- **THEN** the branch is gone from the list and from the repository

#### Scenario: Cancel
- **WHEN** the user chooses `Delete` and then presses `Cancel`, or selects another branch
- **THEN** no branch is deleted and the confirmation disappears

#### Scenario: Not deletable
- **WHEN** the user right-clicks the current local branch
- **THEN** the item `Delete` is grey, and the key `Delete` does nothing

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
- **WHEN** the user chooses `Delete` on local `topic` whose upstream is `origin/topic`
- **THEN** the confirmation shows the box "Also delete the remote branch `origin/topic`", off

#### Scenario: Remote box uses the same name
- **WHEN** local `topic` has no upstream and only `origin/topic` exists with that name
- **THEN** the box names `origin/topic`

#### Scenario: Another name is marked
- **WHEN** the user chooses `Delete` on local `fix` whose upstream is `origin/main`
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
- **WHEN** the user chooses `Delete` on `origin/topic` and confirms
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
- **THEN** the item `Delete`, the key `Delete`, and the confirmation do not start another command until it ends

### Requirement: Rename branch
The system SHALL let the user rename a local branch, the current branch included. The user SHALL start the rename with the item `Rename` in the right-click menu of a local branch row, or with the key `F2` when the branch list has focus and a local branch is selected. A remote branch row SHALL NOT have the item. `Rename` SHALL open a box in the branch panel with the title "Rename `<name>`", an input that holds the old name, and the buttons `Rename` and `Cancel`. On `Rename`, the system SHALL run `git branch -m -- <old> <new>` with the trimmed new name. `Rename` SHALL be disabled when the trimmed input is empty, and while another branch command, Fetch, Pull, or Push runs. The system SHALL NOT overwrite a branch that exists, and SHALL NOT change the remote branch or the upstream setting of the branch.

#### Scenario: Rename a branch
- **WHEN** the user right-clicks local branch `topic`, chooses `Rename`, types `topic2` over the old name, and presses `Rename`
- **THEN** branch `topic2` exists, `topic` is gone, the box closes, and the branch list and the graph show `topic2`

#### Scenario: Rename by key
- **WHEN** a local branch is selected, the branch list has focus, and the user presses `F2`
- **THEN** the rename box opens for that branch

#### Scenario: Rename the current branch
- **WHEN** the user renames the current branch
- **THEN** HEAD is on the new name and the new name carries the current-branch mark

#### Scenario: Remote branch has no item
- **WHEN** the user right-clicks a remote branch row
- **THEN** the menu has no `Rename`, and `F2` does nothing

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
- **WHEN** a create box, a rename box, or a delete confirmation is open and the user opens another one
- **THEN** the first box closes and only the second shows

#### Scenario: The branch goes away
- **WHEN** the rename box is open and a reload shows that the branch no longer exists
- **THEN** the box closes

#### Scenario: Remote and upstream stay
- **WHEN** the user renames `foo`, whose upstream is `origin/foo`
- **THEN** `origin/foo` still exists and the upstream of the renamed branch is still `origin/foo`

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
