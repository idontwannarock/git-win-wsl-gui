## ADDED Requirements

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