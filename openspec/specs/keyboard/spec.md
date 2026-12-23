# keyboard Specification

## Purpose
Define every key of the app in one keymap that the user can change in a file or in the settings screen, and a switch that turns all keys off.

## Requirements

### Requirement: One keymap for the keys of the app
The system SHALL define every key that the app binds in one keymap: the name of the action, the default key (an action may have none), and the regions where the key works. The keys of the app are the keys that move the focus, move the selection in a list, and run an action of a list. The system SHALL NOT bind a key of the app anywhere else. The keys of the text inputs, the keys of the diff view, and the `Enter` and `Space` activation of a focused element that has a click action come from the UI libraries and are not part of the keymap.

#### Scenario: A default key works
- **WHEN** the user has no `keymap.txt` and presses the default key of an action in a region of that action
- **THEN** the action runs

#### Scenario: A key works only in its regions
- **WHEN** the user presses the default key of a branch list action while a file list has the focus
- **THEN** the action does not run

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

### Requirement: Keymap file
The system SHALL read the file `%LOCALAPPDATA%\git-win-wsl-gui\keymap.txt` at the start. A line `name = key` SHALL replace the key of the action `name`, in every region of that action. The line `name = none` SHALL remove the key of the action. The values `none`, `true`, and `false` SHALL not depend on the letter case. When a file has several lines for one action, the last good line SHALL win. The line `enabled = false` SHALL turn the keymap off. The system SHALL write the file only when the user changes a key or the switch in the settings screen, and then SHALL change only the line of that action (or of `enabled`) and keep every other line as it is. The file SHALL be apart from the files that the app writes (`tabs.txt`, `window.txt`). A missing file SHALL mean the default keymap. A leading BOM SHALL be ignored. A blank line and a line that starts with `#` SHALL be skipped. A file that is not valid UTF-8 SHALL count as unreadable: the system SHALL write the reason to `app.log` and use the default keymap.

#### Scenario: Change a key
- **WHEN** `keymap.txt` has the line `branch.rename = f3` and the app starts
- **THEN** `F3` renames the selected branch and `F2` does not

#### Scenario: Remove a key
- **WHEN** `keymap.txt` has the line `working.discard = none`
- **THEN** `Delete` does not discard in the Unstaged list, and the menu item `Discard` still works

#### Scenario: No file
- **WHEN** `keymap.txt` does not exist
- **THEN** every action has its default key, or no key when it has no default key

#### Scenario: A file with a BOM
- **WHEN** `keymap.txt` starts with a BOM and its first line is `enabled = false`
- **THEN** the keymap is off

#### Scenario: The app keeps the lines it did not change
- **WHEN** `keymap.txt` has a comment line, an unknown line, and `branch.rename = f3`, and the user sets `branch.rename` to `f4` in the settings screen
- **THEN** the file keeps the comment and the unknown line, and has `branch.rename = f4` in place of the old line

### Requirement: A bad line does not stop the app
The system SHALL ignore a line that names an unknown action, holds an unknown key, gives `enabled` a value other than `true` or `false`, or is part of a key clash. The system SHALL compare keys after it lowercases them and sorts their modifiers. The system SHALL check clashes in the final table, after it applies all lines, so the order of the lines does not matter. The window-wide keys and the keys of a region SHALL count as one group. An ignored line SHALL have no effect: the action keeps the key it had before that line. A line that clashes SHALL be reverted to the default key of its action (to no key when the action has none), and when that revert makes a new clash, the system SHALL revert that line too. The system SHALL write the reason to `app.log`. The app SHALL start.

#### Scenario: Unknown action
- **WHEN** `keymap.txt` has the line `branch.fly = f5`
- **THEN** the line has no effect, `app.log` names the line and the reason, and the app starts

#### Scenario: Unknown key
- **WHEN** `keymap.txt` has the line `branch.rename = entr`
- **THEN** the line is ignored, `app.log` names the line, and `F2` still renames

#### Scenario: Swap two keys
- **WHEN** `keymap.txt` has the lines `branch.checkout = f2` and `branch.rename = enter`
- **THEN** `F2` checks out and `Enter` renames, in either order of the lines

#### Scenario: Two actions with one key
- **WHEN** `keymap.txt` gives `f2` to `branch.checkout` and does not change `branch.rename`, which keeps `f2`
- **THEN** the line for `branch.checkout` is ignored and `app.log` says that `f2` is already taken

#### Scenario: A region key against a window key
- **WHEN** `keymap.txt` has the line `branch.checkout = tab`
- **THEN** the line is ignored and `Tab` still moves the focus

### Requirement: Turn the keymap off
The system SHALL turn off every key that the app binds, `Tab` and `Shift+Tab` included, when `keymap.txt` has the line `enabled = false`. The text inputs SHALL keep their text editing keys. The app SHALL stay fully usable with the mouse. The `README.md` SHALL state which keys stay on: the `Enter` and `Space` activation of a focused element, and `ctrl-c` and `ctrl-a` of the diff view.

#### Scenario: Keymap off
- **WHEN** `keymap.txt` has the line `enabled = false`, and the user presses `Delete` in the branch list
- **THEN** nothing happens, and the right-click menu of the branch still has `Delete`

#### Scenario: Typing in an input with the keymap off
- **WHEN** the keymap is off and the user types in the commit message box
- **THEN** the text, the arrow keys, and `Backspace` work

### Requirement: A changed key that a UI library also binds is reported
The system SHALL compare each key that the user changed in `keymap.txt` with the keys that the UI libraries have registered. When a library key is the same key, the system SHALL write one line to `app.log` for that action. The line names the action, the key, and every library context that binds the key. The system SHALL still bind the key. The system SHALL NOT write such a line for a default key, including a line of `keymap.txt` that repeats the default key, and SHALL NOT write it while the keymap is off. A library key that does nothing (`NoAction`), and the `Tab` and `Shift+Tab` of the library `Root` that the app unbinds, SHALL NOT count. A library key with more than one keystroke, or with the platform or function modifier, SHALL NOT count.

#### Scenario: A changed key that a library binds
- **WHEN** `keymap.txt` has `branch.rename = enter` and a library binds `enter` in the context `PopupMenu`
- **THEN** `app.log` has a line with `branch.rename`, `enter`, and `PopupMenu`, and the key stays bound

#### Scenario: The default keys give no line
- **WHEN** the user has no `keymap.txt`
- **THEN** `app.log` has no line about a library key

#### Scenario: A changed key that no library binds
- **WHEN** `keymap.txt` has `branch.rename = f3` and no library binds `f3`
- **THEN** `app.log` has no line about a library key

### Requirement: The settings screen has a key
The keymap SHALL have the action `settings.open` with the default key `ctrl-,` in the region Window. The action SHALL open the settings screen.

#### Scenario: Open the settings from the keyboard
- **WHEN** the user presses `ctrl-,` and no settings screen is open
- **THEN** the settings screen opens

### Requirement: The keys of the region Window work after the focused element is gone
The system SHALL give the focus back to the closest element that is still shown (at worst the active tab) when the focused element is no longer shown (for example a closed prompt box) and no dialog is open, so that the keys of the region `Window` (`tab.next`, `tab.previous`, `tab.close`, `tab.open`, `settings.open`, `focus.next`, `focus.previous`) keep working. The system SHALL NOT take the focus from an open dialog.

#### Scenario: A prompt box closed by a click on Cancel
- **WHEN** the user opens the rename box with `F2`, clicks `Cancel`, and presses `ctrl-tab`
- **THEN** the next tab becomes active

#### Scenario: A dialog is open
- **WHEN** a dialog is open and the user presses `ctrl-w`
- **THEN** no tab closes

### Requirement: An open menu swallows the keys of the app
The system SHALL NOT run any action of the app keymap while a right-click menu is open, except through the keys that the menu binds itself (for example `up`, `down`, `enter`, `escape`). This covers the keys of every region, the region `Window` too. The menu SHALL stay open when such a key is pressed. This SHALL hold for a key that the user rebinds.

#### Scenario: A list key with a menu open
- **WHEN** the branch `topic` is selected, the user right-clicks `wip`, and presses `Delete`
- **THEN** no dialog opens and the menu stays open

#### Scenario: A window key with a menu open
- **WHEN** a menu is open and the user presses `ctrl-w`
- **THEN** no tab closes and the menu stays open

#### Scenario: A key of the menu
- **WHEN** a menu is open and the user presses `down` and then `enter`
- **THEN** the menu moves to the next item and runs it

#### Scenario: The menu is closed
- **WHEN** the user presses `escape` to close the menu and then `delete` in the branch list
- **THEN** the dialog "Delete" opens for the selected branch

#### Scenario: A rebound key
- **WHEN** the user sets `branch.delete = f9`, right-clicks a branch, and presses `f9`
- **THEN** no dialog opens and the menu stays open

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
