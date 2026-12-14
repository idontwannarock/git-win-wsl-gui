## 1. Keymap

- [x] 1.1 Tests in `keymap.rs`: six rows have no default key and keep their regions; a line gives a key and `none` takes it away; a clash reverts to `none`; `set_key` checks the libraries for an action without a default.
- [x] 1.2 `Row.key` becomes `Option<&'static str>`; the table, `revert_clashes`, `set_key`, `decode`, `library_clashes`, `settings.rs` `reset`.

## 2. Docs

- [x] 2.1 README: the key table (`none`), the sentence about default keys, the three sentences that named the removed keys.
- [x] 2.2 `openspec/follow-ups.md`: item 8.42 (the roadmap of the manual features, decided 2026-12-14) and three new open items (built-in conflict editor, interactive rebase, notes).

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate --specs`.
- [x] 3.2 Release exe, real keys (2026-12-14): in the branch list `Insert` does nothing; after the key `f4` was given to `branch.create` in the settings screen (written to `keymap.txt`), `F4` opens the create box; the settings screen shows `none` for `branch.create` and `Reset to default` leaves it `none`; `F2` and `Delete` still work.
