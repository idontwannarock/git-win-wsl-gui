## 1. Code

- [x] 1.1 Tests in `exec.rs`: unknown distro, distro without git, git failures left alone, success left alone, `wsl.exe` spawn error, Windows location unchanged, real unknown distro.
- [x] 1.2 `wsl_failure`, `name_distro`, and the two callers in `exec.rs`.

## 2. Docs

- [x] 2.1 `openspec/follow-ups.md`: 8.4 and 8.14 done; roadmap item 2 done.

## 3. Check

- [x] 3.1 `cargo test --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --release`, `openspec validate wsl-error-message`.
- [x] 3.2 Hand check on the release build: a tab with the path `\\wsl.localhost\NoSuchDistro\home\x` shows the distro name and the reason.