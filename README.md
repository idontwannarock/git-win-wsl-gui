# git-win-wsl-gui

A fast Git GUI for Windows, written in Rust. It works with repositories on Windows and inside WSL.

The app does not reimplement Git. It runs the real `git` for every action:

- A Windows path (`C:\code\repo`) runs `git.exe`.
- A WSL path (`\\wsl$\Ubuntu\home\me\repo` or `\\wsl.localhost\Ubuntu\home\me\repo`) runs `wsl.exe -d Ubuntu --cd /home/me/repo --exec git`. The repository uses the Git of its own distro.

The UI uses [gpui](https://crates.io/crates/gpui-pre) and [gpui-component](https://crates.io/crates/gpui-component).

## What v1 does

- Open a repository. Open several repositories in tabs.
- Show the multi-branch commit graph. The app reads history in pages, so a repository with 100,000 commits opens fast.
- Show a commit with its files and a unified diff.
- Show the working tree: staged and unstaged files, with a live diff.
- Stage and unstage a file. Stage all. Discard the changes of one file, of all tracked files, of one hunk, or of selected lines. Create a commit. Amend the last commit.
- List local and remote branches. Check out, create, rename, and delete a branch, also on the remote.
- Fetch, pull, and push.

v1 does not do: hunk or line staging, side-by-side diff, rebase, stash, merge editor, light theme, macOS, Linux.

## Requirements

- Windows. The app is tested on Windows 11.
- `git` on Windows, in `PATH`. The app uses `git switch`, so Git 2.23 or newer.
- For repositories in WSL: WSL, and `git` installed inside each distro that holds a repository.
- Open only repositories you trust. Git runs the hooks and the settings of a repository (for example `core.fsmonitor`). This app runs Git, so it does the same.
- To build: Rust (edition 2024, a current stable toolchain).

## Install

Download `git-win-wsl-gui-<version>-windows-x64.zip` from the [Releases](../../releases) page. Unzip it and run `git-win-wsl-gui.exe`. The file is not code-signed, so Windows SmartScreen can show a warning. The `.sha256` file next to the zip holds its checksum.

## Build and run

```
cargo build --release
target\release\app.exe
target\release\app.exe C:\code\repo
```

The optional argument is a repository to open at start. Without it, press **Open repository...**.

To check the code:

```
cargo test
cargo clippy -- -D warnings
cargo build --release
```

The WSL tests use the distro `Ubuntu`. Set `GITCORE_WSL_DISTRO` to use another distro. Without a usable distro, the WSL tests do nothing and still pass. A passing `cargo test` on such a machine does not test the WSL path.

## Keyboard

Each key runs one action. A key works only while its region has the focus. The region `Window` works everywhere. Only the frequent actions have a default key. An action with the key `none` has no default key: its right-click menu item still works, and you can give it a key in the settings screen. These are the default keys:

| Name | Key | Region |
| --- | --- | --- |
| `focus.next` | `tab` | Window |
| `focus.previous` | `shift-tab` | Window |
| `list.previous` | `up` | BranchList, HistoryList, FilesList, StagedList, UnstagedList |
| `list.next` | `down` | BranchList, HistoryList, FilesList, StagedList, UnstagedList |
| `branch.checkout` | `enter` | BranchList |
| `branch.delete` | `delete` | BranchList |
| `branch.rename` | `f2` | BranchList |
| `branch.merge` | `none` | BranchList |
| `branch.create` | `none` | BranchList |
| `branch.create_here` | `none` | BranchList, HistoryList |
| `working.toggle` | `space` | StagedList, UnstagedList |
| `working.discard` | `delete` | UnstagedList |
| `working.discard_all` | `none` | UnstagedList |
| `working.remove_untracked` | `none` | UnstagedList |
| `working.discard_hunk` | `none` | ChangesDiff |
| `working.discard_lines` | `none` | ChangesDiff |
| `tab.next` | `ctrl-tab` | Window |
| `tab.previous` | `ctrl-shift-tab` | Window |
| `tab.close` | `ctrl-w` | Window |
| `tab.open` | `ctrl-t` | Window |
| `settings.open` | `ctrl-,` | Window |

- `focus.next` and `focus.previous` move the focus in visual order. The focused element has an accent-colored ring.
- `list.previous` and `list.next` select the previous or next row.
- `branch.checkout` checks out the selected branch. `branch.delete` deletes it, after a question. `branch.rename` renames the selected local branch. `branch.create` creates a branch at the current commit.
- `branch.create_here` creates a branch at the selected branch (local or remote) in the branch list, and at the selected commit in the history list. It opens the same box as `Create branch here` in the right-click menu.
- `branch.merge` opens the same question as `Merge into current branch` in the right-click menu of a branch.
- `working.toggle` stages or unstages the selected file. `working.discard` discards the selected unstaged file, after a question.
- `working.discard_all` and `working.remove_untracked` open the same question as `Discard all changes` and `Remove all untracked files` in the Unstaged header menu. Nothing is lost before you confirm.

- `working.discard_lines` discards the selected lines of the diff, after a question.
- `working.discard_hunk` discards the hunk that holds the earlier end of the selection, after a question. The menu item `Discard this hunk` still uses the hunk under the mouse pointer.
- Both work only in the diff of an unstaged file, and only after you select lines (see `Discard selected lines` under Changes). A click or a drag over the text selects no line. Both do nothing without a selection, when the selection is outside every hunk, while a git command runs, and for a file that cannot be restored. They ask the same question as the menu items. While the right-click menu of the diff is open, the keys do nothing.

The regions are: `BranchList` (the branch panel), `HistoryList` (the commit history), `FilesList` (the files of the selected commit), `StagedList` and `UnstagedList` (the two lists of the Changes tab), `ChangesDiff` (the diff of the Changes tab). The other sections of this file name the default keys. If you changed or removed a key, use the right-click menu instead.

### Settings screen

Press the gear button at the right end of the tab bar, or `settings.open` (`ctrl-,`), to change the keys in a dialog. It lists all actions of the table above. The gear button works also while the keymap is off.

- Click the key box of a row, then press the new key. The next key combination is the new key and runs no action. `escape` cancels, so `escape` cannot be a key. A click outside the key box cancels too.
- A key that another action has in an overlapping region, or that a UI library binds, is refused. The row says who owns the key, and the dialog waits for another key. The default key of an action is always accepted.
- Right-click a row for `Clear` (no key) and `Reset to default`. The switch `Keys on` turns the whole keymap on or off (`enabled`).
- A change is saved to `keymap.txt` first and then applied at once, without a restart. If the save fails, the row shows the error and nothing changes. The app changes only the line of that action (or `enabled`): comments, blank lines, and lines it does not know stay. A `keymap.txt` that is not valid UTF-8 is not overwritten.
- The app reads `keymap.txt` at start only. A hand edit while the app runs shows after a restart, and the next change in the dialog replaces only its own line.

### Change the keys by hand

Create the file `%LOCALAPPDATA%\git-win-wsl-gui\keymap.txt`. The app reads it at start, so restart the app after a change by hand. The settings screen writes the same file. One line holds `name = key`:

```
enabled = true
branch.checkout = f3
working.discard = none
```

- A key is one key with the modifiers `ctrl`, `alt`, and `shift` in front, joined by `-`: `ctrl-shift-d`. The letter case and the order of the modifiers do not matter. The key is `a` to `z`, `0` to `9`, `,`, `f1` to `f12`, `up`, `down`, `left`, `right`, `enter`, `space`, `tab`, `delete`, `insert`, `home`, `end`, `pageup`, `pagedown`, `escape`, or `backspace`. A sequence of keys is not possible.
- `name = none` removes the key of that action.
- A name has one key for all its regions. A key may not appear twice in `Window` and a region, or twice in one region. You can swap two keys (`branch.checkout = f2` and `branch.rename = enter`).
- A line that the app cannot use (an unknown name or key) is ignored: the action keeps the key it had before that line. A line that clashes with another key is the exception: its action goes back to its default key. The app writes the reason to `app.log` (see Debug log). The app does not stop. Blank lines and lines that start with `#` are skipped.
- A line with the same name twice: the last good line counts.
- A key that you changed and that a UI library also binds (for example `escape`, which the right-click menu and the inputs use) stays bound. The app writes one line to `app.log` that names the contexts of the library. Both can run, so the result depends on where the focus is. The app writes this line only for keys that you changed, and not while the keymap is off. The default `enter`, `up`, and `down` are also used by the right-click menu (see below).
- Windows takes some chords before the app sees them, for example `alt-f4`, `alt-tab`, and `ctrl-alt-delete`. A key of the table with such a chord may never reach the app. The app does not check this. A chord with the Windows key cannot be set in `keymap.txt`.
- While a right-click menu is open, the menu uses `enter`, `escape`, and the arrows. Another key of the table can still reach the list behind the menu (tried: `Delete` opens the delete question).

### Turn all keys off

`enabled = false` turns off every key of the table above, `Tab` and `Shift+Tab` included. The navigation keys of the diff view (arrows, `PageUp`, `PageDown`, `Home`, `End`) are off too. The app then works with the mouse only. Any value other than `true` or `false` is ignored, and the keys stay on.

These keys stay on, because the app cannot turn them off or they are not navigation:
- `Enter` and `Space` on a focused button or other clickable element. The UI library handles them. With the keymap off, `Tab` cannot move the focus to such an element.
- The text editing keys of the inputs (the commit message, the branch name).
- `ctrl-c` (copy) everywhere in the window, and `ctrl-a` (select all) in the diff view.

## Tabs

Each tab holds one repository. Press `+` to open a repository in a new tab. Click a tab to show it. Press `×` on a tab, or click it with the middle mouse button, to close it.

- A repository that is already open is not opened twice. The app shows its tab.
- A tab keeps its state while you look at another tab: the commits, the scroll position, the selection, and the commit message you typed.
- Only the tab you look at reads the Git status every 2 seconds. A tab in the background runs no Git command, except to finish the read of a repository you just opened.
- When you close a tab, the commit message you typed in it is lost. The app does not ask.
- The app saves the open tabs in `%LOCALAPPDATA%\git-win-wsl-gui\tabs.txt` and opens them again at the next start. A tab reads its repository when you first show it.

Keys for tabs (see Keyboard): `tab.next` (`ctrl-tab`) and `tab.previous` (`ctrl-shift-tab`) switch to the next or previous tab and wrap around at the ends; with one tab they do nothing. `tab.close` (`ctrl-w`) closes the active tab, and `tab.open` (`ctrl-t`) opens the folder picker like the `+` button. They work wherever the focus is. `tab.close` asks no question, like the `×` button.

## Window

The app saves the position, the size, and the maximized state of the window in `%LOCALAPPDATA%\git-win-wsl-gui\window.txt` when you close the window. The next start opens the window the same way. A maximized window keeps its normal size for the restore button.

- A first start, a damaged file, or a saved window that is not usable gives the default window: centered, 1280 x 800 pixels or 90 percent of the screen. A window is not usable when it is smaller than 400 x 300 pixels, or when its top middle or its center is outside the screen (for example, you unplugged a monitor). A window closed on a second monitor opens on that monitor.
- The app saves only when you close the window. A crash or a kill from the task manager keeps the previous saved window.

## Changes

The file lists show no `Stage`, `Unstage`, or `Discard` button. Right-click a file row: an unstaged file has `Stage` and `Discard`, a staged file has `Unstage`. The item acts on the row under the pointer. `Stage all`, the commit message box, `Amend`, and `Commit` stay on screen.

- **Discard**: right-click a file in the Unstaged list and choose `Discard` (or select it and press the `Delete` key), then press `Discard` again to confirm. A changed or deleted file goes back to the content of the index (`git restore --worktree`). An untracked file is deleted from disk (`git clean -f`). Staged changes of the same file stay. A discard cannot be undone. The item `Discard` is grey for a conflicted file and a file you added with `git add -N`.
- **Discard all changes**: right-click the header "Unstaged" and choose `Discard all changes`. The question shows the number of files. It restores every changed or deleted tracked file to the content of the index. It keeps untracked files, staged changes, conflicted files, and files added with `git add -N`. The item is grey when no file can be restored. The paths go on the command line, so a work tree with thousands of changed files can pass the limit of the operating system; then the command fails and the app shows the error.
- **Remove all untracked files**: right-click the header "Unstaged" and choose `Remove all untracked files`. The question shows the number of untracked files. After you press `Remove`, the app deletes every untracked file that the Unstaged list shows. It keeps tracked files, staged changes, ignored files, and empty folders. A removed file is not in Git, so it cannot come back. The item is grey when the list has no untracked file. The paths go on the command line, so a work tree with thousands of untracked files can pass the limit of the operating system; then the command fails and the app shows the error. A folder that holds another Git repository stays: the app does not count it and does not remove it.
- **Discard this hunk**: select an unstaged file, right-click a line of the diff, and choose `Discard this hunk` (or give `working.discard_hunk` a key, select a line, and press it; the key takes the hunk of the selection). The hunk is the block (`@@`) that holds that line. The app asks first, then reverses only that hunk with `git apply -R`. Other hunks and staged changes stay. The item is grey for a staged file, an untracked file, a binary file, and a line outside any hunk. If the file changed after the diff was drawn, Git refuses and the app shows its message. A discard cannot be undone. With `core.autocrlf=true`, a file that has LF line endings is rewritten with CRLF, and `git status` can list it as modified with an empty diff until the next `git add`.
- **Discard selected lines**: select an unstaged file, select lines in the diff, right-click, and choose `Discard selected lines` (or press the key that you gave `working.discard_lines`). Press and drag on the line numbers, or hold `Shift` and press the up or down key. The selection may cross hunks. The app asks first, then reverses only the selected added and removed lines with `git apply -R`. Context lines, other lines, and staged changes stay. A selection on one side takes only the lines of that side: to bring back a removed line and drop its replacement, drag from the removed line to the added line. The item is grey when nothing is selected, when the selection has only context lines, and in the same cases as `Discard this hunk`. A discard cannot be undone. The `core.autocrlf` note of `Discard this hunk` applies here too.
- **Conflicts**: when a merge, rebase, cherry-pick, or revert stops, a line above the lists shows it, for example "Merging · 2 conflicts". A conflicted file has the mark `!`. Edit it in your editor, then stage it to mark it resolved. `Continue` works when no conflict is left. `Abort` asks first, then undoes everything since the operation started.
- **Amend**: press `Amend` next to the commit button. If the message box is empty, it shows the message of the last commit. Change the message, stage more files if you want, and press `Amend commit`. The staged files go into the last commit. With nothing staged, only the message changes. `Amend` is grey on a branch with no commit. If the last commit is already pushed (the branch has an upstream and is not ahead of it), a warning line "Already pushed. Push is refused after the amend." shows above the buttons while `Amend` is on. The warning does not block the amend. After the amend, the next push is refused, because the history changed. The app never forces a push.

## Branches

The branch panel is on the left of a repository. It shows only the list. Every action is an item in the right-click menu of a branch row, or a key on the focused list. A box opens at the bottom of the panel when an action needs a name or a question. At most one box shows. `Cancel`, or a click on a branch, closes it.

- **Checkout**: double-click a branch, press `Enter`, or right-click it and choose `Checkout`. The item is grey for the current branch. A remote branch makes a tracking local branch.

- **Create**: right-click the header "Branches" or the empty part of the list and choose `New branch` (or press the key that you gave `branch.create`). The box shows "Start: the current commit", an input, and `Create` and `Cancel`. Type a name and press `Create` (or `Enter`). The new branch starts at the current commit, and the app checks it out. Changes in your work tree stay. Git decides which names are valid, and the app shows its message when it refuses one.
- **Create at another place**: right-click a commit in the history, or a local or remote branch in the branch panel, and choose `Create branch here`. The box shows "Start: ..." with that place. Type a name and press `Create`: the new branch starts there, and the app checks it out. A failed `Create` keeps the box, the name, and the start; a successful one closes it. The new branch does not track the start branch; the first `Push` sets its upstream.
- **Merge**: right-click a local or remote branch and choose `Merge into current branch` (or press the key that you gave `branch.merge`). The box asks "Merge ... into ...?" and has the check box "Always create a merge commit", off at the start. With the box off, Git moves the branch forward when it can, and makes a merge commit when it cannot (your Git setting `merge.ff` can change this). With the box on, the app runs `git merge --no-ff`, which makes a merge commit also when Git could move the branch forward. When there is nothing to merge, the app says so and changes nothing. A merge with conflicts opens the Changes tab. The item is grey for the current branch and while a merge, rebase, cherry-pick, or revert is stopped.
- **Delete**: right-click a local branch that is not the current branch and choose `Delete` (or select it and press the `Delete` key), then press `Delete` again to confirm. The confirmation has a box "Force (delete even if not merged)", off at the start. With the box off, the app runs `git branch -d`. Git refuses a branch that is not fully merged, and the app shows its message and keeps the confirmation open. With the box on, the app runs `git branch -D`, which drops the commits that no other branch holds. A local branch that has a remote branch gets a second box, "Also delete the remote branch `<remote>/<name>`", off at the start. The box names the remote branch. That is the upstream of the local branch, or else the remote branch with the same name (the only one, or the one on `origin`). When the name of that remote branch differs from the local name (for example, `fix` tracks `origin/main`), the label is bold and a red line says so, because the tick would delete a branch with another name. With the box on, the app deletes the local branch first. It deletes the remote branch only when the local delete worked, so a refused `git branch -d` leaves the remote branch alone. If the remote delete then fails (for example, no network), the local branch is already gone, and the app shows the message of Git.
- **Delete a remote branch**: right-click a remote branch such as `origin/topic` and choose `Delete` (or select it and press the `Delete` key), then press `Delete` again to confirm. The app runs `git push origin --delete topic` and says that this removes the branch from the remote server. There is no force box, because Git has no force mode for it. The command never asks for a password at a terminal. A branch that someone else already deleted counts as deleted, and the app removes the stale entry from the list.
- **Rename**: right-click a local branch (the current branch too) and choose `Rename`, or select it and press `F2`. A box shows the old name in an input. Type the new name and press `Rename` (or `Enter`). The app runs `git branch -m`. Git refuses a name that exists or is not valid, and the app shows its message and keeps the box open. The rename changes only the local branch. The remote branch keeps its name, and the upstream of the renamed branch still names the old remote branch, so `Push` of that branch is refused by Git until you fix the tracking outside the app.

## Remote

The buttons **Fetch**, **Pull**, and **Push** are at the top right of a repository.

- **Fetch** runs `git fetch --all --prune`. It also removes remote-tracking branches that the remote deleted.
- **Pull** runs `git pull --ff-only`. It moves the branch only when that is a fast-forward. When the branch and its upstream both have new commits, the app shows the message of Git and changes nothing. Fix that case in a terminal (`git merge` or `git rebase`).
- **Push** runs `git push`. A branch with no upstream goes to the remote `origin`, and the app sets that branch as its upstream. A push that the remote refuses shows the message of Git. The app never forces a push.
- `Pull ↓2` means the branch is 2 commits behind its upstream. `Push ↑1` means it is 1 commit ahead. The numbers change after a fetch.
- While a command runs, the three buttons are grey, and staging, commit, and checkout wait.
- The result ("Fetched", "Pushed", or the message of Git) shows in one line at the bottom of the window. The line is always there, so a short result moves nothing. A long error makes the line taller, up to 120 px, and it scrolls above that.
- A command never asks for a password at a terminal. It fails with the message of Git. A credential helper that has its own window (Git Credential Manager) still works. For SSH, load the key into `ssh-agent` first.

## Large repositories

Run this once in a big repository:

```
git maintenance start
```

It keeps a commit-graph file up to date in the background. Git then reads history much faster, and so does this app. The app does not ask Git to write a commit-graph file into your repository.

## Debug log

The app writes a log to `%LOCALAPPDATA%\git-win-wsl-gui\app.log`. The log lists:

- each `git` command with its exit code, its run time, and the start of its error text,
- errors from the commit history reader,
- the keymap at start: the number of actions, keys on or off, and one line per ignored line of `keymap.txt`,
- panics, with a backtrace.

When the file grows past 10 MB, the app renames it to `app.log.old` and starts a new file. The log can hold parts of your commit messages and paths.

## Fonts and license

The app embeds two fonts under the SIL Open Font License 1.1. The files and licenses are in `crates/app/assets/fonts/`:

- Host Grotesk (UI text)
- Atkinson Hyperlegible Mono (hashes and code)

The project uses the Apache-2.0 license. See `LICENSE`.

## Project layout

- `crates/gitcore`: Git engine with no UI. It runs `git` and parses its output.
- `crates/app`: the gpui app.
- `openspec/`: specs, design, and tasks. `openspec/follow-ups.md` lists open work.
- `.github/workflows/`: `ci.yml` checks every push; `release.yml` builds and publishes a release when you push a tag such as `v0.1.0`.
- `docs/architecture/`: architecture notes.
