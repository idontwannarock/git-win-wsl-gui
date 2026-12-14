## ADDED Requirements

### Requirement: An open menu swallows the keys of the app
The system SHALL NOT run any action of the app keymap (the list keys and the keys of the region `Window`) while a right-click menu is open, except the keys that the menu binds itself (`up`, `down`, `left`, `right`, `enter`, `escape`). The menu SHALL stay open when such a key is pressed. This SHALL hold for a key that the user rebinds, and SHALL NOT apply when the keymap is off.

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
