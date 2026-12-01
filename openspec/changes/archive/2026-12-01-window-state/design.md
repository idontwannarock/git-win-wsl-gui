## Context

`main.rs` opens the window with `default_size`, centered in the visible area of the primary display. `tab_session.rs` already keeps a small text file in `%LOCALAPPDATA%\git-win-wsl-gui` and treats a missing or damaged file as "nothing saved". gpui gives `Window::window_bounds()` (`Windowed`, `Maximized` with the restore bounds, or `Fullscreen` with the restore bounds) and `Window::on_window_should_close`. This version of gpui has no observer for bounds changes.

## Goals / Non-Goals

**Goals:** the next start shows the window where and how big it was. A bad file or a missing monitor never gives an unusable window.

**Non-Goals:** saving while the user drags; per-monitor memory; full screen.

## Decisions

**D1. Save at close, not at each move.** `window.on_window_should_close` runs when the user closes the window; it saves and returns `true`. Alternative: save in `render` when the bounds differ. Rejected: a side effect in render, and about one write per frame while the user drags. Cost: a crash or a kill from the task manager keeps the previous saved window. (laziness-protocol, minimize-reader-load)

**D2. One small text file, one line.** `window.txt` holds `windowed|maximized x y width height` in whole pixels, for example `maximized 120 80 1280 800`. For `maximized` the numbers are the restore bounds. A full screen window is saved as `windowed` with its restore bounds. Alternative: JSON. Rejected: needs a parser dependency for four numbers; `tab_session.rs` set the plain-text habit. The file has no version field: a future format change makes `decode` return `None`, which means the default size. (foundational-thinking)

**D3. A pure rule decides if a saved window is usable.** `usable(saved, screens) -> Option<WindowBounds>` takes the visible bounds of every display. It returns the saved window and the index of its screen, or `None` when the width is under 400 or the height is under 300, when the point at the top middle of the window (`x + width / 2`, `y + 10`) is in no screen, or when the center of the window is not in that same screen. The top middle is where the user grabs the title bar, so a window that passes can always be moved back. The center rule is the rule of gpui: `check_given_bounds` accepts the bounds only if their center is on the display of the window, and that display is the primary one unless `WindowOptions.display_id` says otherwise. So `main.rs` passes the id of the chosen screen as `display_id`. Without both, a window saved on a second screen, or a tall window near the bottom edge, silently opens with the default bounds. (Found by the correctness review.) A screen changed to a smaller resolution can leave a window bigger than the screen. That window passes, and the user can resize it. `None` gives the default window of `default_size`. Alternative: clamp the saved window to the nearest screen. Rejected: more code and more cases for a rare event. (model-the-domain, boundary-discipline: the file is outside input)

**D4. Seams for tests.** Tests run on `encode`, `decode`, and `usable` only; they need no window. The wiring in `main.rs` is checked by hand with the real exe (prove-it-works): move, resize, close, start; maximize, close, start; save a window on a screen that is not there.

## Risks / Trade-offs

- A crash loses the last move. Accepted (D1).
- With two monitors of different scale, gpui pixels are logical pixels of the current scale. A window saved on a 150 percent monitor and opened when that monitor is gone is handled by `usable`. A change of scale on the same monitor can move the window a little. Accepted.
