## ADDED Requirements

### Requirement: The keys of the region Window work after the focused element is gone
The system SHALL give the focus back to the closest element that is still shown (at worst the active tab) when the focused element is no longer shown (for example a closed prompt box) and no dialog is open, so that the keys of the region `Window` (`tab.next`, `tab.previous`, `tab.close`, `tab.open`, `settings.open`, `focus.next`, `focus.previous`) keep working. The system SHALL NOT take the focus from an open dialog.

#### Scenario: A prompt box closed by a click on Cancel
- **WHEN** the user opens the rename box with `F2`, clicks `Cancel`, and presses `ctrl-tab`
- **THEN** the next tab becomes active

#### Scenario: A dialog is open
- **WHEN** a dialog is open and the user presses `ctrl-w`
- **THEN** no tab closes
