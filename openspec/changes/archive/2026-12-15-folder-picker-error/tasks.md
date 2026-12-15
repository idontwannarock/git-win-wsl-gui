## 1. Code

- [x] 1.1 Tests in `shell.rs`: a chosen folder opens, a cancel is silent, a failure has the reason.
- [x] 1.2 `folder_choice` and the notification in `choose_folder`.

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: 8.12 done, 8.3 closed with the reason.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate folder-picker-error`.
- [x] 3.2 Hand check with real keys: `+`, then `Esc` in the picker; no notification shows.
