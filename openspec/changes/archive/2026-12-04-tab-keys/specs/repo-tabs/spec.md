## ADDED Requirements

### Requirement: Tab keys
The system SHALL give the keymap an action, with a default key, for switching to the next tab, switching to the previous tab, closing the active tab, and opening a repository (the folder picker). The keys SHALL work wherever the focus is. Switching SHALL wrap around: the next tab of the last tab is the first tab, and the previous tab of the first tab is the last tab. With one tab, switching SHALL change nothing. With no tab, switching and closing SHALL do nothing. The close key SHALL close the tab in the same way as the close button of the tab.

#### Scenario: Next tab wraps
- **WHEN** the last of three tabs is active and the user presses the key of the next tab
- **THEN** the first tab is active

#### Scenario: Previous tab wraps
- **WHEN** the first of three tabs is active and the user presses the key of the previous tab
- **THEN** the last tab is active

#### Scenario: Close the active tab
- **WHEN** a tab is active and the user presses the close key
- **THEN** that tab closes and its right neighbor (or its left neighbor, for the last tab) becomes active

#### Scenario: Open a repository
- **WHEN** the user presses the open key
- **THEN** the folder picker opens, as it does for the `+` button
