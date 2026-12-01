## Why

The window always opens at the default size, in the middle of the screen. A user who moves or resizes the window must do it again at every start. Follow-up 8.22 says the app does not remember the size and position of the last session.

## What Changes

- When the window closes, the app saves its position, its size, and whether it is maximized in `%LOCALAPPDATA%\git-win-wsl-gui\window.txt`.
- At the next start, the window opens with the saved position and size, and maximized if it was maximized. A maximized window keeps its normal size for the restore button.
- The saved window is used only when it is safe: the file is valid, the size is not tiny, and the top middle of the window is on a screen. A monitor that is gone, or a damaged file, gives the default size from `default_size` (centered, 1280 x 800 or 90 percent of the screen).
- Not in this change: saving while the window moves (a crash loses the last change), remembering the screen by name, full screen mode.

## Capabilities

### New Capabilities
- `window-state`: remember the window position, size, and maximized state between starts.

### Modified Capabilities
- None.

## Impact

- New `crates/app/src/window_state.rs`: `encode`, `decode`, `load`, `save`, and the pure rule `usable`.
- `crates/app/src/main.rs`: read the saved window at start, write it when the window closes.
- `README.md` note. `openspec/follow-ups.md`: 8.22 note.
