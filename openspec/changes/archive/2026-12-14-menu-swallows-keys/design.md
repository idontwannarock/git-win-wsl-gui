## Context

All right-click menus of the app (eight `context_menu` sites: seven in the main window, one in the settings dialog) use `ContextMenuExt::context_menu`, so they all open a `PopupMenu`. The menu is a `deferred(anchored(...))` child of the trigger element. The key context of the trigger (for example `BranchList`) stays in the dispatch path, and the key context `PopupMenu` is deeper than it. gpui picks the binding of the deepest context first. A `NoAction` binding in a deeper context disables the key for the shallower ones; the app already uses this for `Root` (`tab`) and `Diff`.

## Decisions

### Swallow in the menu context, with `NoAction`
`key_bindings` adds one `NoAction` binding in the context `PopupMenu` for every key of the keymap that the menu does not bind itself. One rule covers all the menus and both kinds of keys (list keys and the keys of the region `Window`).

Why (model-the-domain, minimize-reader-load): the rule "a menu that is open owns the keyboard" is one structure, not a check in each list or in each action handler. It is the same mechanism as the existing `library_unbindings`.

Tried and dropped:
- Close the menu on an unknown key: the user wanted nothing to happen, and the key would be lost.
- A check in each handler (`if menu_open`): 7 regions and 20 actions, and the next action would bring the bug back.
- Only the list keys: `ctrl-w` would still close a tab behind the menu. One rule for all is simpler.

### The keys come from the keymap and from the library
The swallowed keys are the keys of the current `Keymap` (a key that the user rebinds, and not a removed one), minus the keys that the library binds in `PopupMenu`. The menu keys are read from the key bindings at the time (`library_keys`), so a new key of a library update is not swallowed by mistake. Without the exclusion `up`, `down`, `enter` (also default keys of `list.previous`, `list.next`, `branch.checkout`) would be blocked and the menu would stop working.

Order matters: a binding without a context (the keys of the region `Window`) gets the deepest depth in gpui, and on equal depth the binding that was added later wins. So `key_bindings` adds the swallowing bindings after all the bindings of the app. The first build added them first, and the real-key check showed `ctrl-w` closing a tab behind an open menu.

The bindings of the app are dropped at every `rebind` (`kept_library` knows a `NoAction` binding in `PopupMenu` as its own), so a key that the user rebinds does not stay swallowed.

With the keymap off `key_bindings` returns before it adds them: the app binds no key, so nothing falls through.

### Test seam
- Pure: `swallowed_by_menu(keymap, menu_keys)` (which keys, the default keymap, a rebound key, a removed key, a shared key once), and `kept_library` (the bindings of the app are dropped, the library ones stay).
- By hand with real keys on the release exe (prove-it-works): the app has no gpui test harness. The red state was shown first (`Delete`, `F2`, `insert` through the menu on 2026-12-09, see 8.40 in `openspec/follow-ups.md`). Checks: right-click `wip`; `Delete`, `F2`, `insert`, `ctrl-b`, `space`, `ctrl-w`, `ctrl-tab` do nothing and the menu stays; `Down` and `Enter` still move and run the menu; `Escape` closes it and the keys work again.

## Risks

- The order of the bindings is not covered by a unit test (`key_bindings` needs an `App`); only the real-key check covers it.
- `KeyBinding::load` fails on a key that gpui cannot parse. The key is skipped; the same keys are bound with `key_binding` for the app, which records a failure in the trace.
- A key that a user binds to an action and that the library menu also binds (`up`, `down`, `left`, `right`, `enter`, `escape`) is not swallowed: the menu uses it. This is the same rule that refuses such keys for a rebind (`Refusal::Library`).
- The menu `Clear` / `Reset to default` inside the settings dialog (`settings.rs:199`) swallows the keys of the app too. The menu keeps `escape` and `enter`, so nothing it needs is blocked. It was not pressed by hand.
