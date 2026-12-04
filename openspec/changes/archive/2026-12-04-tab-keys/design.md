## Context

- `Shell` (`shell.rs`) owns the `TabList<Tab>`. It has `activate(index)`, `close(index)`, and `choose_folder()` for the mouse. `FocusNext` and `FocusPrevious` are handled on the root `div` of `Shell`.
- The keymap table (`keymap.rs`) has the region `Window` with no key context, so a `Window` key works wherever the focus is.
- The source of `gpui-base` 0.10.0, `gpui-component` 0.10.0, and `gpui-pre` 0.3.12 has no binding for `ctrl-tab`, `ctrl-shift-tab`, `ctrl-w`, or `ctrl-t` (the only hits are tests inside gpui).

## Decisions

### D1. Keys

The browser convention: `ctrl-tab` and `ctrl-shift-tab` switch, `ctrl-w` closes, `ctrl-t` opens. A user knows them. All four have `ctrl`, so a stray key cannot start them. `ctrl-tab` is not the `tab` of `focus.next`: gpui matches the exact modifiers, so there is no clash, and the `Root` unbinding of `tab` does not touch it. Windows does not take these chords. Not checked by running: the chords were not pressed by hand (the hand-check tool cannot press a modifier; the hand check remaps them to function keys).

The names use the prefix `tab` (the tab bar), like `focus` and `list`. They are in the region `Window` because a tab key must work from every list, input, and diff.

### D2. Wrap-around

`TabList::next()` and `TabList::previous()` give the index of the next or previous tab and wrap at the ends. They are pure and tested. With zero tabs or one tab they give `None`: the review found that `activate` of the active tab is not a no-op (it moves the focus to the view, starts a status read, and writes `tabs.txt`), so "do nothing" is a property of the list and the handler skips a `None`.

### D3. The handlers reuse the mouse paths

`tab.next` and `tab.previous` call `activate` with the index from the list. `tab.close` calls `Shell::close_active`, which calls `close` with the active index. `tab.open` calls `choose_folder`. No new behavior to test beyond D2 (principle: laziness-protocol). The handlers need a `Window` and an `App`, so no unit test calls them; the hand check does.

### Results of the hand check (debug exe, 2026-12-04)

- Three tabs (`rd-repo`, `dk-repo`, `tk-repo`), `keymap.txt` with `tab.next = f7`, `tab.previous = f8`, `tab.close = f9`, `tab.open = f12` (the hand-check tool cannot press a modifier). `app.log`: `keymap: 19 actions, keys on`.
- With the first tab active: `F8` (previous) makes the last tab active (wrap). `F7` (next) makes the first tab active (wrap), and `F7` again makes the second. `F9` (close) closes the second tab, and its right neighbor `tk-repo` becomes active.
- Not checked: `tab.open` (a native folder dialog does not show in the screenshot of the app window, and an open dialog would stay behind); the default chords `ctrl-tab`, `ctrl-shift-tab`, `ctrl-w`, `ctrl-t`; the keys against Windows and the desktop (follow-up 8.40).

## Risks

- `ctrl-w` closes a tab with no question. The mouse `×` and the middle click do the same today, and a closed tab only drops its view: the repository is not touched. Accepted.
- A text input with the focus: the `Window` binding has no context and so it outranks a key of an input context. The libraries bind none of the four chords (see Context), so no input loses a key.
