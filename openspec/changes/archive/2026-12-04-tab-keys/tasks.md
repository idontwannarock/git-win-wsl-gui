## 1. Slice: the keys

- [x] 1.1 Red (`no method named neighbor`) then green: `TabList::neighbor(step)` in `tab_list.rs` with wrap-around. Tests: next from the last tab gives the first and the other way round; one tab gives itself; no tab gives `None`.
- [x] 1.2 Red (`tab.next` had no key) then green: actions `TabNext`, `TabPrevious`, `TabClose`, `TabOpen` and rows `tab.next` = `ctrl-tab`, `tab.previous` = `ctrl-shift-tab`, `tab.close` = `ctrl-w`, `tab.open` = `ctrl-t` (region `Window`) in `keymap.rs`. A test checks the four default keys and the region; the README test covers the table. 200 app tests passed, clippy clean.
- [x] 1.3 `shell.rs`: four handlers on the root `div` that call `step_tab` (a new method that calls `activate`), `close`, and `choose_folder`. No unit test calls them (they need a `Window`); the hand check covers them.
- [x] 1.4 README: the four rows, the Tabs section (the tab bar is no longer mouse only).

## 2. Slice: check and close

- [x] 2.1 Result in design, "Results of the hand check".
- [x] 2.2 Results: 200 app tests and 312 gitcore tests passed; clippy clean; `cargo build --release` finished; the change validates. `cargo test`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate --specs`, follow-up 8.17 done, archive.
