## Context

`working_rows` builds the file rows; a click selects a row (`select_working`). `toggle_selected(side)` stages or unstages the selected file (the `Space` key) and moves the selection to the next file. `ask_discard` reads the selection, and `DiscardPrompt::ask` accepts only a file with `can_discard()`. The `Discard` button is disabled by `can_discard_selected()`. `branch-menu` set the pattern: a row menu whose items select the row and then call the method that the key calls.

## Goals / Non-Goals

**Goals:** a mouse path for stage and unstage; no resident `Discard` button; a key for every item.

**Non-Goals:** the commit message box, `Stage all`, `Amend`, `Commit` (resident on purpose); changing the discard question or the discard rules.

## Decisions

**D1. One pure rule lists the menu of a row.** `file_actions(side, file, busy) -> Vec<(FileAction, bool)>` with `FileAction { Stage, Unstage, Discard }`: staged rows give `Unstage`; unstaged rows give `Stage` and `Discard`; each is enabled when no command runs, and `Discard` also needs `file.can_discard()`. The menu builder only maps the list to items. The rule is testable without a window, and the menu has no second copy of "who may discard". (model-the-domain; test-behavior-not-implementation)

**D2. A menu item selects the row, then acts.** `Stage` and `Unstage` call `select_working(side, path)` and then `toggle_selected(side)`; `Discard` calls `select_working` and then `ask_discard`. The three paths (menu, `Space`, `Delete`) end in the same methods. `toggle_selected` already moves the selection to the next file; the menu does the same. (minimize-reader-load)

**D3. The key `Delete` asks to discard.** On the focused Unstaged list only. `ask_discard` gets the busy guard that `ask_delete` has, because the button no longer guards it. The question and the `Discard` and `Cancel` buttons of the confirmation stay (they are the confirmation, shown after the action). `Delete` is a key that makes no character, so it cannot type into an input (found in `branch-menu`).

**D4. What stays resident.** `Stage all` (acts on the whole group), the commit message box with `Amend` and `Commit` (the most frequent action; the user chose to keep them for now), and the header and diff menus.

## Risks / Trade-offs

- Discoverability: a user must right-click. The README lists the menu and the keys.
- `Delete` for a discard is a strong key. The confirmation question stays, so a key press never discards at once.
