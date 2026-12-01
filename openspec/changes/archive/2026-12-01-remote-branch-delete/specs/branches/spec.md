## MODIFIED Requirements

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
