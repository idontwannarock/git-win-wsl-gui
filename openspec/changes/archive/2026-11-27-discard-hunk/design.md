## Context

The diff of an unstaged file is the text of `git diff` for that file (`worktree_file_patch`, kept in `Working.patch_text`) shown by the `gpui-component` `Diff` view. The view reports the line under the pointer with `on_line_hover` as a `DiffLinePosition` (path, side `Original` or `Modified`, one-based line). `gitcore` has no way to give input to a Git command on stdin.

## Goals / Non-Goals

**Goals:**
- Discard the hunk that the user points at, with one confirmation, from a right-click menu in the diff.
- Git decides whether the patch still fits the file. The app does not guess.

**Non-Goals:**
- Discard of selected lines (next change).
- Stage or unstage of a hunk.
- A hunk in a staged diff, an untracked file, a binary file, or a commit diff.

## Decisions

### D1. Reverse the displayed patch with `git apply -R`
The app keeps the patch text that it showed. When the user chooses the item, `hunk_patch(patch, N)` cuts the file header (the lines before the first `@@`, without the lines `old mode` and `new mode`) and hunk N out of that text. `gitcore::hunk::discard_hunk(location, hunk)` runs `git apply -R` with that text on stdin. The mode lines go, so a discard never reverts a `chmod` (found in review). `git apply` checks the context lines against the file. If the file changed in a way that breaks the context, Git refuses, the app shows the git error, and the file stays (principle: boundary-discipline, Git is the one check at the boundary; the app does not re-diff and compare).
Alternative: run `git diff` again and pick hunk N of the new text. Rejected: a changed file could move hunk N, and the app would discard a hunk that the user did not see.
Alternative: `git checkout -p` with scripted answers. Rejected: it reads a terminal, and its answer script depends on the hunk order.

### D2. Which hunk holds the line
The pure function `hunk_at(patch, side, line) -> Option<usize>` parses each `@@ -a,b +c,d @@` header. For side `Original` the hunk range is `a .. a+b`. For side `Modified` it is `c .. c+d`. A removed line reports `Original`, an added or context line reports `Modified`. A line that is in no range gives `None`. A hunk with a zero count (a pure add or a pure delete) has an empty range on one side, so only the other side can match (principle: model-the-domain, one function holds the rule and tests cover it).
The side of a hovered line in the unified view must be confirmed by hand in the app; the unit tests only fix the rule.

### D3. The prompt keeps the patch that it asked about
`DiscardTarget` gets a third case `Hunk { path, patch }`. `patch` is the one-hunk patch (file header plus that hunk, from `hunk_patch`), cut when the user chooses the item. A reload between the question and the press does not change which hunk is discarded.
Alternative: store the whole patch and an index, and cut at confirm time. Rejected in review: it needs a "no such hunk" error branch for a state that the app cannot reach, and a pair that must stay in step.

### D4. A new `run_with_input` in `exec.rs`
It spawns the same command as `run`, with stdin piped, writes the input on a second thread (so a full pipe cannot block), and reads the output. It works for `git.exe` and for `wsl.exe --exec git` alike. No temp file is needed, so no Windows path has to be converted for WSL (principle: laziness-protocol).

### D5. The menu
The `Diff` is wrapped in a `div` with an id and `.context_menu(...)`. The menu closure reads the hovered line that `on_line_hover` stored in `Working`, and calls `hunk_at`. The item is disabled when no hunk is found, when the app is busy, or when the shown diff is not an unstaged tracked-file diff. The item only asks. The confirmation runs the action (same as one file and all files).

### D6. Test seams
- `gitcore::hunk`: `hunk_at` (sides, edges between hunks, zero-count hunks, no match), `hunk_patch` (header plus one hunk), `discard_hunk` on a temporary repository (only that hunk is reversed; staged part stays; a deleted-file hunk; a CRLF file with the system `core.autocrlf`; a changed file gives a git error and no change).
- `app`: pure transitions of `DiscardPrompt` for `Hunk`.
- The menu and the hover side are checked by hand in the app.

### D8. The hovered line is counted, not overwritten
The `Diff` reports `Some(line)` when the pointer enters a line and `None` when it leaves one. When the pointer moves down, the new line reports first and the old line reports `None` after it, so a plain "last report wins" field ended at `None` and the item was grey (found in review, reproduced by hand). `HoverTracker` counts enters and leaves: `enter` adds one and sets the line, `leave` removes one and clears the line only at zero, `reset` clears both. `finish_working_patch` calls `reset` when it replaces the patch, so a line measured on an old patch is never read against a new one (principle: model-the-domain, one small type with unit tests).

### D7. A failed index action keeps its error
The hand check showed that a refused hunk discard showed no error. Cause: `finish_action` stored the error in `Working.error`, and the status read that follows every action set `Working.error` to `None`. The same loss hit a failed `Stage all` (reproduced with a `.git/index.lock` file). The error now lives in its own field `action_error`, set by `finish_action` on every action end (the error, or `None`) and not touched by a status read (principle: fix-root-causes). A pure test seam does not exist, because `Working::new` needs a gpui context; the hand check covers it.

## Risks / Trade-offs

- The hover side in the unified view may not be what D2 assumes. The hand check in task 4 decides. If it is wrong, `hunk_at` changes, and the tests change with it.
- A patch of a file with invalid UTF-8 is lossy in the app text, so `git apply` refuses it. The user sees a git error and nothing changes. A refused discard is safe.
- Line endings: `git apply` writes the file with the `core.autocrlf` conversion. A test covers a CRLF file with and without the system setting. Known wart: with `core.autocrlf=true` and a work-tree file that has LF endings, the file is rewritten with CRLF, its size changes, and `git status` keeps listing it as modified with an empty diff until the next `git add` or `git restore`. No content is lost.
