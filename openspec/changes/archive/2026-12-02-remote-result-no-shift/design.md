## Context

`sync_note_line` returned an element only when a note existed. It sat as a sibling between the toolbar row and the main area in a flex column. A new sibling above the main area moves the main area down and shortens it.

## Decisions

### D1. Move the line below the main area

Elements above the line do not move when the line appears. The toolbar, the tabs, and the top of the branch list stay.

### D2. Reserve one line at all times

Only moving the line to the bottom was not enough. The first hand check showed that the "Unstaged" header moved up by 12 px and the commit box by 24 px when "Fetched" appeared, because the main area got shorter. The line now always has `min_h` of one line (20 px, `NOTE_LINE_HEIGHT`), also when there is no note. The pixel compare of two screenshots (before and after `Fetch`) showed no change between the rows y=119 and y=803; only the button state and the line text changed.

Cost: 20 px of empty space at the bottom of every repository view. Alternatives not chosen:
- Show the line only when it has text: it moves the main area every time (the failed first try).
- Put the line in the toolbar: a Git error has many lines and would be cut.
- Overlay the line on the main area: it would cover the commit box in the Changes tab.

### D3. An error may still move the bottom

An error line grows up to 120 px (`NOTE_MAX_HEIGHT`) and takes height from the main area. This happens after a failed command, when the user reads the message and does not click a row. It is accepted.

### D4. No unit test

The rule is a layout rule of gpui elements (as in `confirm-no-shift`). The check is by hand with screenshots.

## Risks

- `NOTE_LINE_HEIGHT` is a number that must be at least the line height of `text_xs`. A theme with a larger font would make one line taller than the reserved height, and the layout would move by the difference.
