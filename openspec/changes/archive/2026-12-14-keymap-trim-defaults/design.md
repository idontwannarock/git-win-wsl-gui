## Context

Each `Row` of `TABLE` in `crates/app/src/keymap.rs` has a required default key. The settings screen, `keymap.txt`, and the clash check already handle an action with no key (`name = none`, `Binding.key: Option<String>`). Only the default is required today.

## Decisions

### `Row.key` is an `Option`
`None` means no default key (type-system-discipline: the state "no default" is a value, not an empty string that every reader must remember to test). The code that read `row.key` changes at six places: the revert of a clash (the default is `none` for such an action), `set_key` (a key equal to the default is always accepted; with no default every key is checked against the libraries), `decode` (starts as `None`), `library_clashes`, the reset in the settings screen, and the tests.

### Which actions keep a key
Rule (decided 2026-12-14 with the user): a default key only for an action that is frequent or needed, and only when the key is easy to remember and to press. Kept (14): `tab`, `shift-tab`, `up`, `down`, `enter`, `delete` (branch delete, discard), `f2`, `space`, the four tab chords (browser standard), `ctrl-,` (editor standard). Dropped (6): `insert`, `ctrl-b`, and four `ctrl-shift` chords of rare or dangerous actions. Menu items stay, so no action is lost.

### The README keeps the test
The test `the_readme_table_lists_every_action_with_its_default_key_and_regions` stays and prints `none` for an action without a key, so the table cannot drift from the code.

### Test seam
Pure functions on the decoded keymap: `decode("")` has no key for the six rows and the right regions; a line gives a key and `none` takes it away; a clash reverts to `none`; `set_key` checks libraries for an action without a default. The real-key check covers what the unit tests cannot: `Insert` in the branch list does nothing, and a key given in `keymap.txt` opens the box.

## Risks

- A user who used one of the six keys loses it. Accepted: the app is at 0.x and the user decided it.
- The spec text of `branches` and `ui-theme` named `Insert`; both are modified in this change.
- A user who pressed `Reset to default` on one of the six actions earlier has a line such as `branch.create = insert` in `keymap.txt`. A line wins, so that user keeps the old key. This is the rule of the file, not a defect of the trim.
- When a line of one of the six clashes with another action, the action goes back to its default, which is no key. The log line says "goes back to its default: none".
