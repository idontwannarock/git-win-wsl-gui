## MODIFIED Requirements

### Requirement: The menu items of the lists have a key
The system SHALL give an action in the keymap, with a default key, to every item of the right-click menus of the lists and of the diff of the Changes tab: `Discard all changes`, `Remove all untracked files`, `Create branch here`, `Discard this hunk`, and `Discard selected lines`. A key SHALL act on the selected row, and in the diff on the selection. The key of `Discard this hunk` SHALL act on the hunk that holds the earlier end of the selection. A key SHALL do nothing when the diff has no selection. An action that needs a question SHALL ask the same question as the menu item, and SHALL follow the same limits (nothing while a git command runs, nothing for a file that cannot be restored).

#### Scenario: Discard all from the keyboard
- **WHEN** the Unstaged list has the focus and the user presses the key of `Discard all changes`
- **THEN** the app asks the same question as the menu item

#### Scenario: Create a branch at the selected commit
- **WHEN** the history list has the focus, a commit is selected, and the user presses the key of `Create branch here`
- **THEN** the branch panel shows "Start: ..." with that commit, as the menu item does

#### Scenario: Discard the hunk of the selection
- **WHEN** the diff of an unstaged file has the focus, a line of the second hunk is selected, and the user presses the key of `Discard this hunk`
- **THEN** the app asks "Discard this hunk of <name>?" for the second hunk

#### Scenario: Discard the selected lines
- **WHEN** the diff of an unstaged file has the focus, lines are selected, and the user presses the key of `Discard selected lines`
- **THEN** the app asks "Discard the selected lines of <name>?"

#### Scenario: No selection
- **WHEN** the diff has no selection and the user presses the key of `Discard this hunk`
- **THEN** nothing happens
