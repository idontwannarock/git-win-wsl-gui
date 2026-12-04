## ADDED Requirements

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
