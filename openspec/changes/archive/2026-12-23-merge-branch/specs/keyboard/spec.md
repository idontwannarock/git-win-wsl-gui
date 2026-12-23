## MODIFIED Requirements

### Requirement: The menu items of the lists have a key
The system SHALL give an action in the keymap to every item of the right-click menus of the lists and of the diff of the Changes tab: `Discard all changes`, `Remove all untracked files`, `Create branch here`, `Merge into current branch`, `Discard this hunk`, and `Discard selected lines`. These actions have no default key, and the user can give them a key. A key SHALL act on the selected row, and in the diff on the selection. The key of `Discard this hunk` SHALL act on the hunk that holds the earlier end of the selection. A key SHALL do nothing when the diff has no selection. An action that needs a question SHALL ask the same question as the menu item, and SHALL follow the same limits (nothing while a git command runs, nothing for a file that cannot be restored).

#### Scenario: Discard all from the keyboard
- **WHEN** the user gave `working.discard_all` a key, the Unstaged list has the focus, and the user presses that key
- **THEN** the app asks the same question as the menu item

#### Scenario: Create a branch at the selected commit
- **WHEN** the user gave `branch.create_here` a key, the history list has the focus, a commit is selected, and the user presses that key
- **THEN** the branch panel shows "Start: ..." with that commit, as the menu item does

#### Scenario: Merge the selected branch
- **WHEN** the user gave `branch.merge` a key, the branch list has the focus, a branch that is not the current one is selected, and the user presses that key
- **THEN** the branch panel asks "Merge ... into ...?", as the menu item does

#### Scenario: Discard the hunk of the selection
- **WHEN** the user gave `working.discard_hunk` a key, the diff of an unstaged file has the focus, a line of the second hunk is selected, and the user presses that key
- **THEN** the app asks "Discard this hunk of <name>?" for the second hunk

#### Scenario: Discard the selected lines
- **WHEN** the user gave `working.discard_lines` a key, the diff of an unstaged file has the focus, lines are selected, and the user presses that key
- **THEN** the app asks "Discard the selected lines of <name>?"

#### Scenario: No selection
- **WHEN** the user gave `working.discard_hunk` a key, the diff has no selection, and the user presses that key
- **THEN** nothing happens

### Requirement: Some actions have no default key
The actions `branch.create`, `branch.create_here`, `branch.merge`, `working.discard_all`, `working.remove_untracked`, `working.discard_hunk`, and `working.discard_lines` SHALL have no default key. The settings screen SHALL show `none` for an action without a key, and the user SHALL be able to give it a key like any other action. The right-click menu item of such an action SHALL work without a key.

#### Scenario: No default key
- **WHEN** the user has no `keymap.txt` and presses `Insert` in the branch list, or `ctrl-b` in the history list, or `ctrl-shift-d` in the Unstaged list
- **THEN** nothing happens

#### Scenario: Give a key to an action without one
- **WHEN** the user gives `branch.create` the key `f4` in the settings screen and presses `f4` in the branch list
- **THEN** the create box opens

#### Scenario: A line in the keymap file
- **WHEN** `keymap.txt` has the line `working.discard_all = ctrl-shift-d`
- **THEN** `ctrl-shift-d` opens the question "Discard all changes" in the Unstaged list
