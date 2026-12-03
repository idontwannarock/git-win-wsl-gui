## ADDED Requirements

### Requirement: One keymap for the keys of the app
The system SHALL define every key that the app owns in one keymap: the name of the action, the region where the key works, and the default key. The keys of the app are the keys that move the focus, move the selection in a list, and run an action of a list or of a menu. The system SHALL NOT define a key of the app anywhere else. The keys of the text inputs and the `Enter` and `Space` activation of a focused button come from the UI library and are not part of the keymap.

#### Scenario: A default key works
- **WHEN** the user has no `keymap.txt` and presses the default key of an action in the region of that action
- **THEN** the action runs

#### Scenario: A key works only in its region
- **WHEN** the user presses the default key of a branch list action while a file list has the focus
- **THEN** the action does not run

### Requirement: Every menu item has a key
The system SHALL give every item of a right-click menu an action in the keymap, with a default key. The items `Discard all changes`, `Remove all untracked files`, `Create branch here`, and `Discard this hunk` SHALL work from the keyboard. An action that needs a question SHALL ask the same question as the menu item does.

#### Scenario: Discard all from the keyboard
- **WHEN** the Unstaged list has the focus and the user presses the key of `Discard all changes`
- **THEN** the app asks the same question as the menu item

### Requirement: Keymap file
The system SHALL read the file `%LOCALAPPDATA%\git-win-wsl-gui\keymap.txt` once, at the start. A line `name = key` SHALL replace the key of the action `name`. The line `enabled = false` SHALL turn the keymap off. The system SHALL NOT write the file. The file SHALL be apart from the files that the app writes (`tabs.txt`, `window.txt`). A missing file SHALL mean the default keymap.

#### Scenario: Change a key
- **WHEN** `keymap.txt` has the line `branch.rename = f3` and the app starts
- **THEN** `F3` renames the selected branch and `F2` does not

#### Scenario: No file
- **WHEN** `keymap.txt` does not exist
- **THEN** every action has its default key

### Requirement: A bad line does not stop the app
The system SHALL ignore a line that names an unknown action, holds an unknown key, or gives a key that another action already has in the same region. The action of an ignored line SHALL keep its default key. The system SHALL write the reason to `app.log`. The app SHALL start.

#### Scenario: Unknown action
- **WHEN** `keymap.txt` has the line `branch.fly = f5`
- **THEN** the line has no effect, `app.log` names the line and the reason, and the app starts

#### Scenario: Two actions with one key
- **WHEN** `keymap.txt` gives `f2` to `branch.checkout` and `branch.rename` keeps `f2`
- **THEN** the line for `branch.checkout` is ignored and `app.log` says that `f2` is already taken

### Requirement: Turn the keymap off
The system SHALL turn off every key of the keymap, `Tab` and `Shift+Tab` included, when `keymap.txt` has the line `enabled = false`. The text inputs SHALL keep their text editing keys. The app SHALL stay fully usable with the mouse.

#### Scenario: Keymap off
- **WHEN** `keymap.txt` has the line `enabled = false`, and the user presses `Delete` in the branch list
- **THEN** nothing happens, and the right-click menu of the branch still has `Delete`

#### Scenario: Typing in an input with the keymap off
- **WHEN** the keymap is off and the user types in the commit message box
- **THEN** the text, the arrow keys, and `Backspace` work

### Requirement: The README matches the keymap
The `README.md` Keyboard table SHALL list every action of the default keymap with its key. A test SHALL fail when the table and the default keymap differ.

#### Scenario: A key changes in the code only
- **WHEN** a default key changes and the table in `README.md` does not
- **THEN** the test fails
