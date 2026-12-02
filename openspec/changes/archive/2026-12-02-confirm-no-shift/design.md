## Context

The Changes tab column is a flex column with a fixed height: "Staged" header, Staged list (`flex_1`), "Unstaged" header, Unstaged list (`flex_1`), the discard question, and the commit box. Two `flex_1` areas split the height that is left. A new sibling (the question) takes height from that pool, so both areas shrink and everything below the Staged list moves up.

## Decisions

### D1. Put the question inside the Unstaged area

The question becomes the last child of the `flex_1` container of the Unstaged list. The container keeps its size, so the headers and the commit box do not move. The list inside the container is `flex_1` and shrinks by the height of the question. Rows start at the top of the list, so no visible row moves. The last rows go below the edge and scroll.

Alternatives not chosen:
- Reserve the height of the question at all times: it leaves a permanent empty gap, and the user's rule is to keep panels clean.
- Overlay the question on the list: it hides rows without a way to scroll to them.

Principle: minimize-reader-load (one container owns its list and its question; no layout rule spans siblings).

### D2. No unit test

The change is a layout rule in gpui elements. No pure function holds it, and a test of the element tree would test the implementation. The check is by hand: the y position of the "Unstaged" header and of the first row, before and after the question shows.

## Risks

- A long list loses the height of the question; the rows at the bottom scroll out of view while the question shows. This is the cost of D1 and is acceptable.
