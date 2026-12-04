## Context

- The diff of the Changes tab is `Diff::new(state)` from `gpui-component`. It tracks its own focus handle and sets the key context `Diff` (`diff/mod.rs:809-810`). It keeps a selection: `DiffState::selected_lines()` gives a `DiffLineRange` (path, side, start, end side, end) or `None`.
- `Discard selected lines` already reads this selection (`selected_lines_patch` in `working.rs`). `Discard this hunk` reads the line under the mouse pointer (`hovered_hunk`).
- The app wraps the `Diff` in a `div` with the id `working-diff` that also holds the right-click menu (the menu is a child of that `div`). A key context on a `div` that wraps only the `Diff` is in the context stack whenever the `Diff` has the focus, and not when the menu has it.

## Decisions

### D1. The target of the hunk key is the hunk of the earlier end of the selection (user chose to do 8.39 on 2026-12-04)

The follow-up asked to decide the target first. The libraries give a selection and no cursor line, so a "cursor line" would need new state in the app. The hunk that holds the start of the selection needs none (principle: laziness-protocol). The selection has an anchor and a cursor, and a cross-side selection can have its anchor after its cursor (found by the correctness lens), so the key takes the earlier of the two ends: the lower hunk index of the hunks of the two ends. A selection that spans two hunks discards the first one; `Discard selected lines` is the key for a span. The key does nothing without a selection, like the lines key.

The two keys share the rules of the menu items: nothing while a git command runs, nothing for a file that cannot be restored, and the same question (`discard_question`).

### D2. Region and keys

A new region `ChangesDiff` (context name `ChangesDiff`) on a `div` that wraps only the `Diff`, inside the element that holds the right-click menu, so the open menu is not a child of the region and the keys do nothing while the menu is open (found by the correctness lens, checked by hand). The names are `working.discard_hunk` and `working.discard_lines`, like `working.discard` and `working.discard_all` (the prefix means "acts on the working tree"), and the region is `ChangesDiff` and not `DiffView`, because the commit diff of the History tab is a second `Diff` that may get keys later. The user sees the names in `keymap.txt`, so they are fixed before the first release that has them. Both rows have only this region, so there is no clash with the keys of the lists. Default keys: `ctrl-shift-h` (Hunk) and `ctrl-shift-l` (Lines). A chord with `ctrl` so that a stray key cannot start it, like `ctrl-shift-d` and `ctrl-shift-u`. The source of `gpui-base` 0.10.0 and `gpui-component` 0.10.0 has no binding for these two keys in the `Diff` context (the `Diff` context binds only arrows, paging, `home`, `end`, `ctrl-c`, `ctrl-a`). Not checked: the keys against Windows and the desktop (follow-up 8.40).

### D3. One pure function for "the hunk at a line"

The hover and the selection both need "the patch of the hunk that holds line N on side S". `hovered_hunk` does it inline. A free function `hunk_patch_at(patch_text, side, line)` serves both, and has a unit test (principle: model-the-domain).

### Results of the hand check (debug exe, a repo with an unstaged file of two hunks, 2026-12-04)

- `keymap.txt` with `working.discard_hunk = f4` and `working.discard_lines = f5` (the hand-check tool cannot press a modifier): `app.log` has `keymap: 15 actions, keys on` and no failed binding.
- A click on the diff, and a drag over the text, select no line: the item `Discard selected lines` stays grey, and `F4` and `F5` do nothing. A drag on the line numbers selects the whole row.
- With the row `+ line 55` selected (hunk 2): `F5` asks "Discard the selected lines of a.txt?"; after `Cancel` the selection is gone and `F4` does nothing; with the row selected again, `F4` asks "Discard this hunk of a.txt?". After `Discard`, `git diff` shows only the change of hunk 1 (`line 2`), so the key took hunk 2.
- After the review fixes (the keys moved to an inner `div`): the same selection still gives the question with `F4`; with the right-click menu open and a selection, `F5` does nothing.
- Not checked: the default chords (`ctrl-shift-h`, `ctrl-shift-l`); a selection that spans two hunks; the keys while a git command runs; `shift-up` and `shift-down` to make the selection; the keys against Windows and the desktop (follow-up 8.40).

## Risks

- The `Diff` selection: the user selects lines by a drag on the line numbers or by `shift-up` and `shift-down`. A click or a drag over the text gives no line selection (hand check above), and the keys do nothing then. The README says so.
- The keys work only while the `Diff` has the focus. Making a selection focuses the `Diff` (`state.rs` calls `window.focus`), and its focus handle is a tab stop, so `Tab` reaches it.
