## 1. Fix

- [x] 1.1 In `Shell::new`, register `cx.on_focus_lost` that calls `focus_active` unless a dialog is open.

## 2. Check

- [x] 2.1 Debug exe, real keys: `F2` on `topic`, click `Cancel`, `ctrl-tab` changes the tab (before the fix it did not).
- [x] 2.2 Same with `ctrl-,`: the settings dialog opens after a `Cancel` click.
- [x] 2.3 With the settings dialog open, `ctrl-w` and `ctrl-tab` do nothing (3 tabs stay, the active tab stays).
- [x] 2.4 After the fix, `Tab` moves the focus to the first button (`History`). A right-click menu stays open after `Down` and `Escape` closes it.
- [ ] 2.5 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate --specs`.

## 3. Docs

- [x] 3.1 `openspec/follow-ups.md`: mark 8.41 done with the cause and the check.
