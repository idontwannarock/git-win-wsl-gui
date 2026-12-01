## Context

`BranchPanel` holds `confirming_delete: Option<DeletePrompt>`, `renaming: Option<String>`, `start: Option<Start>`, and two input entities (`name` for Create, `rename` for Rename). The buttons `Checkout`, `Delete`, `Create` and the `name` input show all the time. The README says every action except the tab bar works without a mouse; today `Delete` has no key, and `Rename` (added last) has none.

## Goals / Non-Goals

**Goals:** nothing resident in the corner; every branch action in the row menu and on a key; at most one box.

**Non-Goals:** the file lists (`file-menu`); a menu key for the keyboard (gpui has no such open key here); changing what a box does.

## Decisions

**D1. One `Prompt` enum for the three boxes.** `prompt: Option<Prompt>` with `Prompt::Delete(DeletePrompt)`, `Prompt::Rename(String)`, `Prompt::Create(Option<Start>)`. This is the merge that `branch-rename` declined (its task 5.3: "reopen it if a third box comes"). The third box comes now, so two optional fields would become three, and "one box at a time" would depend on every writer clearing the others. With one field the rule is in the type. (type-system-discipline; model-the-domain)

**D2. One input entity for the create box and the rename box.** `input: Option<Entity<InputState>>`, made lazily. Opening a box sets its value: the old name for Rename, empty for Create. `Enter` confirms the box that shows. The delete confirmation has no input. (laziness-protocol: one entity, one subscription instead of two)

**D3. The create box carries its start.** `Create(Option<Start>)`: `None` is "the current commit". The `Clear` button is removed: with the box open only for the time of one create, `Cancel` and a new `New branch` give the same result. The box shows "Start: <label>" or "Start: the current commit". (subtract-before-you-add)

**D4. A finished command closes only its own box.** As in `branch-rename`: `end_rename(from)`, and now `end_create(used)` closes the create box only when its start is still the start that the create used. A create that fails keeps the box, the typed text, and the start. (the behaviour "newer start point stays" moves from the start line to the box)

**D5. A menu item selects the row, then acts.** The delete confirmation, the checkout, and the keys all read the selection. A menu item calls `select_branch(kind, name)` and then the same method as the key. Selecting closes any box, then the action opens its own. So the menu and the key share one path. (minimize-reader-load)

**D6. Keys.** On the focused list with a selected row: `Enter` checks out (exists), `Delete` asks to delete, `F2` asks to rename (local branch only), `Insert` opens the create box at the current commit. The keys act on the selection, the menu acts on the row under the pointer. A letter key such as `n` is not used: the Windows character message that follows the key press would type the letter into the input that the box focuses. `Insert`, `Delete`, and `F2` make no character.

**D7. Menu items.** A branch row: `Checkout` (grey for the current branch), `Rename` (local branches only; absent on a remote row), `Delete` (grey for the current local branch), `Create branch here`. All grey while a command runs. The panel (header and the empty part of the list): `New branch`. Alternative: only the header. Rejected: the empty part under the rows is where the pointer goes; a list that fills the panel has none, so the header stays as the second place.

## Risks / Trade-offs

- Discoverability: a user must know to right-click. The README lists the keys and the menu items.
- `select` closing the box also closes a half-typed create box when the user clicks a row. The input keeps its text until the next open resets it, which is on the next `New branch`. Accepted.
- Nested context menus (row inside panel): the row menu must win on a row. Checked by hand.
