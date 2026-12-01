# window-state Specification

## Purpose
Remember the position, size, and maximized state of the window between starts.

## Requirements

### Requirement: Window position and size are restored
The system SHALL save the position, the size, and the maximized state of the window in `%LOCALAPPDATA%\git-win-wsl-gui\window.txt` when the window closes. At the next start, the system SHALL open the window with the saved position and size, and maximized when it was saved maximized. A maximized window SHALL keep its normal position and size as the restore bounds. The system SHALL use the default window (centered in the visible screen area, 1280 x 800 pixels or 90 percent of the visible area, whichever is smaller) when the file is missing, empty, or damaged, or when the saved window is not usable.

A saved window is usable when its width is at least 400 pixels, its height is at least 300 pixels, the point at its top middle (the horizontal middle, 10 pixels below the top edge) is inside the visible area of a screen, and the center of the window is inside the visible area of that same screen. The system SHALL open the window on that screen.

#### Scenario: Moved and resized window
- **WHEN** the user moves and resizes the window, closes it, and starts the app again
- **THEN** the window opens with the same position and size

#### Scenario: Maximized window
- **WHEN** the user maximizes the window, closes it, and starts the app again
- **THEN** the window opens maximized
- **AND** the restore button gives the size and position the window had before it was maximized

#### Scenario: First start
- **WHEN** no `window.txt` exists
- **THEN** the window opens with the default size, centered

#### Scenario: Damaged file
- **WHEN** `window.txt` holds text that is not a saved window
- **THEN** the window opens with the default size, centered
- **AND** the app does not fail

#### Scenario: Screen is gone
- **WHEN** the saved window has its top middle outside every screen, for example because a monitor was unplugged
- **THEN** the window opens with the default size, centered on the primary screen

#### Scenario: Window on a second screen
- **WHEN** the user closes the window on a screen that is not the primary screen, and starts the app again
- **THEN** the window opens on that same screen, with the same position and size

#### Scenario: Center below the screen
- **WHEN** the saved window has its top middle on a screen but its center outside that screen, for example a tall window near the bottom edge
- **THEN** the window opens with the default size, centered on the primary screen

#### Scenario: Tiny window
- **WHEN** the saved width is under 400 pixels or the saved height is under 300 pixels
- **THEN** the window opens with the default size, centered

