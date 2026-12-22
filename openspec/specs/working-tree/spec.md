# working-tree Specification

## Purpose
Show staged and unstaged files, stage and unstage them, discard the changes of a file, of all tracked files, of one hunk, or of selected lines, create a commit, and amend the last commit.

## Requirements

### Requirement: Working-tree status
The system SHALL list changed files in two groups: staged and unstaged. Untracked files SHALL appear in the unstaged group. Each file SHALL show its change kind (added, modified, deleted, renamed, untracked, conflicted). The periodic refresh SHALL run for the active tab only.

#### Scenario: Mixed changes
- **WHEN** one file is staged and another file is modified but not staged
- **THEN** the first file is in the staged group and the second file is in the unstaged group

#### Scenario: Status refresh
- **WHEN** a file changes on disk in the repository of the active tab
- **THEN** the system updates the lists within 2 seconds, or when the window gains focus

#### Scenario: Background tab
- **WHEN** a file changes on disk in the repository of a background tab
- **THEN** the system updates that tab when the user activates it

### Requirement: Stage and unstage by file
The system SHALL let the user stage and unstage a whole file, with the key `Space` on the selected row of the focused file list (a focused list without a selected row ignores `Space`) or with the items `Stage` and `Unstage` in the right-click menu of a file row. The items SHALL be grey while a command runs. The system SHALL NOT offer hunk or line staging in v1.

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

### Requirement: Commit
The system SHALL create a commit from the staged files and a message with `git commit`. The system SHALL disable the commit action when the message is empty or nothing is staged. The system SHALL apply the user's git config, hooks, and signing settings unchanged.

#### Scenario: Successful commit
- **WHEN** the user enters a message and commits
- **THEN** a new commit appears at the top of the graph and the staged group is empty

#### Scenario: Hook rejects the commit
- **WHEN** a pre-commit hook fails
- **THEN** the system shows the hook output and keeps the message and the staged files

#### Scenario: Empty message
- **WHEN** the message is empty
- **THEN** the commit action is disabled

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

### Requirement: Amend the last commit
The system SHALL let the user amend the last commit with the staged files and a message, with `git commit --amend`. The system SHALL fill an empty message box with the message of the last commit when the user turns amend on. The system SHALL disable amend when the branch has no commit. The system SHALL apply the user's git config, hooks, and signing settings unchanged.

#### Scenario: Amend with staged files
- **WHEN** the user turns amend on, stages a file, and amends
- **THEN** the last commit holds the file and the message, the number of commits does not change, and the staged group is empty

#### Scenario: Amend the message only
- **WHEN** the user turns amend on, changes the message, and amends with nothing staged
- **THEN** the last commit has the new message and the same files

#### Scenario: Message is filled
- **WHEN** the message box is empty and the user turns amend on
- **THEN** the box shows the message of the last commit

#### Scenario: Typed message is kept
- **WHEN** the message box has text and the user turns amend on
- **THEN** the text stays

#### Scenario: No commit yet
- **WHEN** the branch has no commit
- **THEN** the amend toggle is disabled

#### Scenario: Head moves
- **WHEN** amend is on and the head commit changes (a checkout, a pull, or a commit made outside the app)
- **THEN** amend turns off

#### Scenario: Hook rejects the amend
- **WHEN** a hook fails
- **THEN** the system shows the hook output, and keeps the message, the staged files, and the last commit

### Requirement: Discard all changes
The system SHALL let the user discard the work-tree changes of all unstaged tracked files with one item `Discard all changes` in the right-click menu of the Unstaged group header. The system SHALL ask for confirmation, and the question SHALL show the number of files. The system SHALL discard only unstaged files whose content changed (modified, deleted, or type changed). The system SHALL keep untracked files, staged changes, conflicted files, and files with an added, renamed, or copied state. The system SHALL disable the item while a command runs and when no file can be discarded.

#### Scenario: Discard all
- **WHEN** the work tree has modified and deleted tracked files, the user right-clicks the Unstaged header, chooses `Discard all changes`, and confirms
- **THEN** every such file has the content of the index, and none stays in the unstaged group

#### Scenario: The question shows the count
- **WHEN** 3 files can be discarded and the user chooses `Discard all changes`
- **THEN** the question reads "Discard changes to 3 files?"

#### Scenario: Untracked files stay
- **WHEN** the work tree has an untracked file and the user discards all
- **THEN** the untracked file is still on disk and still in the unstaged group

#### Scenario: Staged changes stay
- **WHEN** a file has staged changes and more unstaged changes, and the user discards all
- **THEN** the file stays in the staged group with its staged content

#### Scenario: Conflicted files stay
- **WHEN** the work tree has a conflicted file and a modified file, and the user discards all
- **THEN** the modified file is restored and the conflicted file is unchanged

#### Scenario: Cancel
- **WHEN** the user chooses `Discard all changes` and then presses `Cancel`
- **THEN** no file changes and the question disappears

#### Scenario: Nothing to discard
- **WHEN** the unstaged group has no file that can be discarded, or a command runs
- **THEN** the item `Discard all changes` is disabled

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

### Requirement: Stable layout of the discard question
The system SHALL show a discard question (for a file, for all changes, for untracked files, for a hunk, or for lines) at the bottom of the area of the Unstaged list. The question SHALL NOT move the "Staged" header, the "Unstaged" header, the rows at the top of the lists, or the commit box.

#### Scenario: The question does not move the lists
- **WHEN** the Unstaged list has rows and the user opens any discard question
- **THEN** the "Unstaged" header and every visible row stay at the same place, and only the bottom of the Unstaged list gets shorter

#### Scenario: The question goes away
- **WHEN** the user presses `Cancel` or confirms
- **THEN** the question disappears and the Unstaged list gets its full height back, with no other element moved

### Requirement: Warn before amending a pushed commit
The system SHALL show a warning line in the commit box while amend is on and the head commit is already in the upstream branch. The head commit SHALL count as pushed when the branch has an upstream and is 0 commits ahead of it. The line SHALL say that the commit is pushed and that `Push` will be refused after the amend. The system SHALL NOT block the amend, and SHALL NOT force a push.

#### Scenario: Amend a pushed commit
- **WHEN** the branch has an upstream, is 0 commits ahead, and the user turns amend on
- **THEN** the commit box shows the warning

#### Scenario: Amend an unpushed commit
- **WHEN** the branch is ahead of its upstream, or has no upstream, and the user turns amend on
- **THEN** the commit box shows no warning

#### Scenario: Amend is off
- **WHEN** the head commit is pushed and amend is off
- **THEN** the commit box shows no warning

### Requirement: A stopped operation is shown with Abort and Continue
The system SHALL detect a merge, a rebase, a cherry-pick, or a revert that has started and has not ended, and SHALL show above the file lists of the Changes tab a line with the name of the operation and the number of conflicted files. The line SHALL have an `Abort` button and a `Continue` button. `Abort` SHALL ask in the same line, with the words that everything since the start is undone and without moving the lists, and SHALL run `git <operation> --abort` only after the user confirms. `Continue` SHALL run `git <operation> --continue` without opening an editor, and SHALL be disabled while a conflicted file is left or while another action runs. A right-click on the line SHALL offer the same two actions. When an operation stops again with new conflicts after `Continue`, the system SHALL show the new count and SHALL NOT show an error. The system SHALL show the message of Git when an action fails for another reason. The system SHALL reload the history when `Abort` or `Continue` ends. The system SHALL NOT bind a key to the two actions.

#### Scenario: A merge stops on a conflict
- **WHEN** a merge stops with two conflicted files
- **THEN** the Changes tab shows `Merging · 2 conflicts`, `Abort`, and `Continue`, and `Continue` is disabled

#### Scenario: The conflicts are resolved
- **WHEN** the user stages the last conflicted file of a stopped merge and presses `Continue`
- **THEN** the merge commit is made and the line goes away

#### Scenario: A rebase stops again
- **WHEN** the user continues a rebase and its next commit has a conflict
- **THEN** the line shows `Rebasing · 1 conflict` and no error shows

#### Scenario: Part of a sequence is committed by hand
- **WHEN** a cherry-pick of three commits stops on the first one and the user commits it with the commit box
- **THEN** the line stays, and `Continue` applies the other two

#### Scenario: The user aborts
- **WHEN** the user presses `Abort` and confirms
- **THEN** the operation ends, the files return to the state before it, and the line goes away

#### Scenario: The user does not confirm
- **WHEN** the question of `Abort` is shown and the user presses `Cancel`
- **THEN** the question closes and the operation stays

#### Scenario: A finished rebase leaves no line
- **WHEN** a rebase has ended after a conflict
- **THEN** the Changes tab shows no line

### Requirement: A conflicted file shows a message in place of its diff
The system SHALL show, for a selected conflicted file, the message "This file has conflicts. Edit it in an editor, then stage it to mark it resolved." in place of a diff, and SHALL NOT show a parser error.

#### Scenario: A conflicted file is selected
- **WHEN** the user selects a file marked `!`
- **THEN** the diff area shows the message and no error
