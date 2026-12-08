## MODIFIED Requirements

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
- **THEN** every action has its default key

#### Scenario: A file with a BOM
- **WHEN** `keymap.txt` starts with a BOM and its first line is `enabled = false`
- **THEN** the keymap is off

#### Scenario: The app keeps the lines it did not change
- **WHEN** `keymap.txt` has a comment line, an unknown line, and `branch.rename = f3`, and the user sets `branch.rename` to `f4` in the settings screen
- **THEN** the file keeps the comment and the unknown line, and has `branch.rename = f4` in place of the old line

## ADDED Requirements

### Requirement: The settings screen has a key
The keymap SHALL have the action `settings.open` with the default key `ctrl-,` in the region Window. The action SHALL open the settings screen.

#### Scenario: Open the settings from the keyboard
- **WHEN** the user presses `ctrl-,` and no settings screen is open
- **THEN** the settings screen opens
