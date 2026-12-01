## 1. Slice: file format and usable rule (pure)

- [x] 1.1 (tdd) `crates/app/src/window_state.rs`: `encode` and `decode` of a gpui `WindowBounds`. Tests: windowed and maximized round trip; fractional pixels round to whole numbers; an empty text, a wrong word, a missing number, a number that is not a number, and extra words all give `None`; trailing newline and `\r\n` work.
- [x] 1.2 (tdd) `usable(saved, screens) -> Option<WindowBounds>`. Tests: inside one screen; on the second screen; top middle outside every screen gives `None`; only the left part outside still passes; width 399 and height 299 give `None`; width 400 and height 300 pass; no screens give `None`; a maximized state keeps `Maximized` with its restore bounds.

## 2. Slice: wiring (blocked by 1)

- [x] 2.1 `load` and `save` of `window.txt` (same style as `tab_session.rs`, errors go to `trace`). In `main.rs`: read the file at start, pick `usable` bounds or the default, and register `on_window_should_close` to save `window.window_bounds()`.
- [x] 2.2 Check by hand in the debug exe: move and resize, close, start; maximize, close, start, press restore; damaged file; a saved window on a screen that is not there (edit `window.txt` to `windowed 9000 100 1000 700`); the first start with no file; a saved window of 200 x 150. Result: checked by hand in the debug exe (the outer rectangle of the window before close and after start was the same): move and resize to 150,120 1000x700 came back the same; maximized came back maximized and the restore button gave 150,120 1000x700; `windowed 9000 100 1000 700`, the text `hello world`, a saved 200 x 150, and no file all gave the default window; the app rewrote the file at close.

## 3. Slice: documents and final checks (blocked by 2)

- [x] 3.1 `README.md` note. `openspec/follow-ups.md`: 8.22 note.
- [x] 3.2 Run `cargo test`, `cargo clippy -- -D warnings`, `cargo build --release`, and the tests with an empty `GIT_CONFIG_GLOBAL`. Result: 121 app tests and 276 gitcore tests passed (empty `GIT_CONFIG_GLOBAL`), clippy was clean, `openspec validate` passed, the release build passed.
