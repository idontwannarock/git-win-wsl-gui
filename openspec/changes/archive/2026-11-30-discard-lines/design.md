## Context

`discard-hunk` already keeps the patch text of the shown diff (`Working.patch_text`) and reverses one hunk of it with `git apply -R`. The `gpui-component` `Diff` view selects source lines itself: the user presses and drags on the line numbers, or presses `Shift` with the up or down key. `DiffState::selected_lines()` returns a `DiffLineRange` (path, start side and line, end side and line). A range on one side covers that side's lines between the two numbers. A range that ends on the other side covers the patch body between the two lines, in patch order.

## Goals / Non-Goals

**Goals:**
- Discard exactly the selected added and removed lines, with one confirmation, from the right-click menu of the diff.
- Git decides whether the patch still fits the file.

**Non-Goals:**
- Stage or unstage of lines.
- A shortcut key for the item.
- A selection in a staged diff, an untracked file, a binary file, or a commit diff.

## Decisions

### D1. Cut the displayed patch down to the selected lines, then reverse it
`gitcore::hunk::lines_patch(patch, span)` returns a one-file patch that holds only the selected change lines. For every hunk it keeps these lines:

| Line in the shown patch | Selected | Not selected |
|---|---|---|
| context ` ` | kept | kept |
| removed `-` | kept as `-` | dropped |
| added `+` | kept as `+` | kept as context ` ` |

An added line that stays in the file is context for the reverse patch, because the work tree still holds it. A removed line that stays removed is not in the work tree, so the reverse patch must not mention it. A hunk with no selected change line is left out. The header line of each kept hunk gets new counts. This is the rule of `git add -p` for a reverse patch (principle: model-the-domain, one table holds the rule). `discard_patch` (the old `discard_hunk`) runs `git apply -R` on the result (principle: boundary-discipline, Git checks the context and the app does not re-diff).
Alternative: edit the file in the app. Rejected: it would skip the Git check and the `core.autocrlf` rules.

### D2. The span is made of patch sides, not of gpui types
`gitcore` has no UI types. It takes `LineSpan { start_side, start, end_side, end }` with `PatchSide` (`Old` or `New`), the type that `hunk_at` already uses. The app maps `DiffSide::Original` to `Old` and `DiffSide::Modified` to `New`.

### D3. Which patch lines a span selects
Every patch line has an old number (context and removed lines) and a new number (context and added lines). A span on one side selects each line whose number on that side is between the two numbers. A span that ends on the other side selects the lines between the two end lines in patch order, in either direction, across hunk headers. A span end that matches no line selects nothing. This follows the documented meaning of `DiffLineRange`.

### D4. New header counts and starts
The old count of a kept hunk is its context lines plus its kept `-` lines. The new count is its context lines plus its `+` lines (kept or turned into context), and it equals the new count of the shown hunk. The new start stays. The old start is the new start plus the sum, over all earlier hunks of the file, of (old count minus new count). A hunk that is left out adds 0. A count of 0 puts its start on the line before, as Git does. `git apply` uses the start only as a hint and searches for the context, so a wrong start is not fatal; the counts must be right.

### D5. A no-newline marker follows its line
A line `\ No newline at end of file` stays with the line before it. If that line is dropped, the marker is dropped. No other special case: a selection that makes a patch that Git cannot apply ends with the git error and an unchanged file.

### D6. Read the selection when the menu opens
The menu builder runs at open time. It reads `DiffState::selected_lines()`, builds the patch, and enables the item when `lines_patch` returns a patch. The right-click must not clear the selection; this is checked by hand (task 4.2). The patch is computed again in the click handler for the same reason as `Discard this hunk`: the state of the diff may change between the open and the click.

### D7. One more `DiscardTarget`, the same confirm path
`DiscardTarget::Patch { part, path, patch }` replaces `Hunk`; `part` is `Hunk` or `Lines` and only picks the question ("Discard this hunk of `<name>`?" or "Discard the selected lines of `<name>`?"). One variant, one `ask_patch`, one `ask_discard_patch`, one branch in `keep_if_discardable` and in `confirm_discard` (principle: model-the-domain; review found two copies of one channel). `confirm_discard` runs `discard_patch`.

## Risks / Trade-offs

- A selection that turns a `\ No newline` pair into nonsense makes Git refuse. The user sees the error, the file is safe.
- The `core.autocrlf` wart of `discard-hunk` applies here too (README).
- The old start is a hint only (D4); an error there would show as a refused patch, which the tests would catch.

## Open Questions

- None.
