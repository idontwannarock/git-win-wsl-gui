## Context

`gitcore::index::discard` removes one untracked file with `git clean -f -- <path>`. `discard_all` restores tracked files with `git restore`. The status call uses `--untracked-files=all`, so the Unstaged list shows each untracked file, not its folder. The app asks for confirmation through `DiscardPrompt` and `DiscardTarget`.

## Decisions

### D1. Remove by explicit paths, not `git clean -fd`

`remove_untracked(location, files)` runs `git --literal-pathspecs clean -f -- <paths>` with the path of every untracked file in the list. The command removes exactly what the user sees in the list.

Why not `git clean -fd`: it also removes folders that the list does not show, and it depends on the ignore rules at the time of the call. Principle: boundary-discipline (the list is the contract with the user; the command follows it).

Cost: the paths go on the command line, as in `discard_all`. A work tree with thousands of untracked files can pass the limit of the operating system. The command then fails and the app shows the error. The README says so for `Discard all changes` already; the new text says the same.

Empty folders stay. Git does not list an empty folder, and `git clean -f` with file paths does not remove folders.

A folder that holds another Git repository shows as one untracked entry, with a path that ends in `/`. `git clean -f` does not fail on it: it skips the folder and exits 0 (checked by hand), so the app would show no error and the entry would stay. `WorkingFile::is_removable_untracked` is false for such an entry. `remove_untracked` and the count of the question skip it.

### D2. One new target, one new menu item

`DiscardTarget::Untracked` joins `File`, `All`, and `Patch`. The confirmation box, the busy guard, and the `Cancel` button stay the same code (model-the-domain: one prompt for all discard kinds). The item sits in the same header menu as `Discard all changes`, because both act on the whole Unstaged group.

### D3. The rule lives on `WorkingFile`

`WorkingFile::is_untracked()` is `diff == WorktreeDiff::Untracked`. `remove_untracked` and the app count both use it, so the rule is in one place.

### D4. The question ends when no untracked file is left

`keep_if_discardable` drops a `Untracked` question when the refreshed list has no untracked file, like the `All` question does.

### D5. The count of the question comes from the list at the time it shows

The question reads the count from the current list, like `All`. The files removed are the files in the list at the time the user presses the confirm button.

## Risks

- Data loss: a removed untracked file is not in Git and cannot come back. The confirmation question states the count; it is the only guard. Undo is follow-up 8.32.
