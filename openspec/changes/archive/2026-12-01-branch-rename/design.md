## Context

`BranchPanel` in `crates/app/src/branches.rs` holds the selection, the delete prompt, and the name input of `Create` (`name`, `name_subscription`, made lazily by `ensure_branch_name`). The right-click menu of a branch row comes from `create_branch_here`. Branch commands share the busy state `working.action_task` and end in `finish_branch_command` (reload and refresh).

Checked with Git in a temporary repository: `git branch -m -- foo bar` renames the current branch (HEAD follows) and a branch that is not current; it keeps the upstream (`bar` still shows `[origin/foo]`); it fails with "a branch named 'other' already exists" (exit 128); it fails for `-x` and `a b` ("not a valid branch name"); `bar` to `bar` succeeds and changes nothing.

## Goals / Non-Goals

**Goals:** rename a local branch from the panel; keep the box open with the Git error when Git refuses.

**Non-Goals:** rename on the server; `-M` (overwrite); rename a tag; fix the upstream after a rename.

## Decisions

**D1. One Git call, `branch -m -- <old> <new>`.** `--` makes Git read both names as names, as in `delete`. We use `-m`, not `-M`: Git refuses a name that exists, so a rename never destroys another branch. (laziness-protocol; boundary-discipline: Git validates the name, the app only trims it)

**D2. The rename box is a second prompt in the slot of the delete prompt.** `BranchPanel` gets `renaming: Option<String>` (the old name; pure, testable) and `rename: Option<Entity<InputState>>` with its subscription (made lazily like `name`; the value is set when the box opens). The box shows in the place of the delete prompt, and opening one closes the other, so the panel shows at most one prompt. Alternative: reuse the `Create` name field. Rejected by the user: one field with two meanings is easy to press wrong. (minimize-reader-load)

**D3. Who can be renamed.** `renaming_branch(name)` accepts a local branch that exists in the list, the current branch included. A remote branch or a tag cannot be renamed (the menu item is only on local rows, and the state function checks the kind too, so the rule lives in one place). (model-the-domain)

**D4. The box ends when its branch goes.** `select_branch` of another branch, `Cancel`, and `show_refs` without the old name close the box, as the delete prompt does. A refused rename keeps the box open, the input keeps the typed text, and the Git error shows in the panel. A successful rename closes the box. The new refs hold the new name, so the old name is gone and `show_refs` would close the box too, but `finish_rename` closes it at once.

**D5. The remote and the upstream are left alone.** Git keeps `branch.<new>.merge` at the old remote branch. We do not rewrite it: the user did not ask, and a silent change of a tracking setting is a surprise. The delete confirmation already shows a bold name and a red line when the upstream has another name, so a later delete does not hit the wrong branch without a warning. Listed in the README.

## Risks / Trade-offs

- A renamed branch still tracks the old remote branch. Checked with Git: `git push` of the renamed branch is refused ("The upstream branch of your current branch does not match the name of your current branch"), and the app shows that text. The user can then fix the tracking outside the app. Accepted for now; the README says so.
