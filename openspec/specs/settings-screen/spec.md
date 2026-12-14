# settings-screen Specification

## Purpose
Let the user change the keys of the app in a dialog: record a key, refuse a clash, save to `keymap.txt`, and apply the change at once.

## Requirements

### Requirement: Open the settings screen
The system SHALL show a gear button at the right end of the tab bar, next to the `+` button. A click on the button SHALL open the settings screen as a dialog over the main window. The button SHALL work when the keymap is off.

#### Scenario: Open with the gear
- **WHEN** the user clicks the gear button
- **THEN** a dialog opens with the list of actions

#### Scenario: Gear with the keymap off
- **WHEN** `keymap.txt` has `enabled = false` and the user clicks the gear button
- **THEN** the dialog opens

### Requirement: List of the actions
The settings screen SHALL list every action of the keymap, in the order of the table in the README. A row SHALL show the name of the action and its current key, or a word for "no key". A switch at the top SHALL show and change `enabled`.

#### Scenario: Rows
- **WHEN** the dialog opens with the default keymap
- **THEN** it shows 20 rows, and the row `tab.close` shows `ctrl-w`

### Requirement: Record a key
A click on the key box of a row SHALL start the recording of that row. While the recording runs, the next key combination SHALL become the new key of the row and SHALL NOT run any action. The key `escape` SHALL cancel the recording and change nothing. A press of a modifier alone SHALL NOT end the recording. A click outside the key box SHALL cancel the recording.

#### Scenario: Record a free key
- **WHEN** the user clicks the key box of `branch.rename` and presses `f3`
- **THEN** the row shows `f3`, `keymap.txt` has `branch.rename = f3`, and `F3` renames the selected branch at once

#### Scenario: A key that has an action does not run it
- **WHEN** the user clicks the key box of `branch.rename` and presses `ctrl-w`
- **THEN** no tab closes

#### Scenario: Cancel
- **WHEN** the user clicks a key box and presses `escape`
- **THEN** the row keeps its key and the file does not change

### Requirement: A clash is refused
While the user records a key, the system SHALL refuse a key that another action has in an overlapping region, and a key that a UI library binds in a context of the app (the rules of the library clash check). The row SHALL show a message that names the owner, and the recording SHALL go on. A refused key SHALL NOT change the file or the bindings. The key that the row already has SHALL NOT count as a clash, and the default key of the row SHALL NOT count as a library clash. A key that cannot be written in `keymap.txt` (the Windows key, a key outside the key list) SHALL be refused too, with the message "this key cannot be used".

#### Scenario: Another action has the key
- **WHEN** the user records `ctrl-w` for `branch.rename`
- **THEN** the row shows that `ctrl-w` is used by `tab.close`, and nothing changes

#### Scenario: A library binds the key
- **WHEN** the user records a key that a UI library binds in a context of the app
- **THEN** the row shows the library context as the owner, and nothing changes

### Requirement: Clear and reset
A right-click menu on a row SHALL have `Clear` and `Reset to default`. `Clear` SHALL write `name = none`. `Reset to default` SHALL write the default key, or `name = none` when the action has no default key. The default key that another action holds SHALL be refused as in a record. The menu SHALL be the only place of these two actions.

#### Scenario: Clear a key
- **WHEN** the user chooses `Clear` on the row `working.discard`
- **THEN** the row shows "no key", `keymap.txt` has `working.discard = none`, and `Delete` does not discard at once

#### Scenario: Reset a key
- **WHEN** `branch.rename` has `f3` and the user chooses `Reset to default`
- **THEN** the row shows `f2`, and `F2` renames at once

### Requirement: A change is saved first and then applied
The system SHALL write a change to `keymap.txt` and, only when the write works, SHALL bind the new keys at once, without a restart. The write SHALL go to a temp file in the same folder and then replace `keymap.txt`. The keys that the UI libraries bind SHALL stay as they were. When the write fails, the row SHALL show the error, the bindings and the list SHALL stay as they were. A `keymap.txt` that is not valid UTF-8 SHALL NOT be overwritten: the write fails with an error.

#### Scenario: Applied at once
- **WHEN** the user records `f3` for `branch.rename` and the save works
- **THEN** `F3` renames the selected branch, `F2` does not, and no restart is needed

#### Scenario: Save fails
- **WHEN** the folder of `keymap.txt` cannot be written and the user records a key
- **THEN** the row shows the error, and the old key still works

#### Scenario: Library keys stay
- **WHEN** the user changes a key and then types in the commit message box
- **THEN** the text, the arrow keys, and `Backspace` still work

### Requirement: The switch for the keymap
The switch SHALL write `enabled = true` or `enabled = false` and SHALL turn the keys of the app on or off at once, by the same save and apply as a key change. The gear button SHALL still work.

#### Scenario: Turn the keymap off
- **WHEN** the user turns the switch off
- **THEN** `keymap.txt` has `enabled = false` and `Delete` in the branch list does nothing at once

