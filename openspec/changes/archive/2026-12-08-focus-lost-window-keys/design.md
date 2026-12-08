## Context

`Shell::render` puts the `on_action` handlers of the region `Window` on its root div, which tracks `Shell.focus`. gpui builds the dispatch path from the focused element up to the root. When the focused element is not in the rendered frame, the path is the root node only, and the handlers do not run.

The focused element is not always dropped. In the repro, the rename box of the branch list is removed, but its input state is still alive, so `window.focused(cx)` is `Some`. Only a test against the rendered frame sees the loss (`FocusHandle::contains_focused`, or the focus-lost hook of gpui).

## Decisions

### Use `cx.on_focus_lost` in `Shell`
`Shell::new` registers `cx.on_focus_lost(window, ...)`. gpui calls it at the end of a draw when the focus path of the previous frame was not empty and the path of the new frame is empty. Unless `window.has_active_dialog(cx)`, the listener moves the focus to `window.focus_lost_restore_target(cx)` (the closest ancestor of the lost element that is still in the frame) and falls back to `focus_active` (the `RepoView` of the active tab, or `Shell.focus` when there is no tab). It then calls `cx.notify()`, because a focus move inside a draw does not ask for a new frame, and the focus ring would lag until the next change.

Why this hook (fix-root-causes, minimize-reader-load): it fires for every cause that empties the focus path (a prompt box closes, a tab closes) and costs nothing while the focus is fine. gpui made it for this case ("a workspace refocusing itself"). The restore target is the nearest element that still exists, the target that gpui documents for a focus-lost listener. Checked by hand: after `F2` then `Cancel` it is not the branch list (the prompt box is not inside the list), so `Down` does not move the selection until `Tab` or a click puts the focus in a list; the Window keys work.

Tried and dropped:
- A check in `Shell::render`: it runs before the frame is rendered, so it sees the old frame and the removed element still counts as focused. The repro stayed red.
- A keystroke interceptor that refocuses: gpui builds the dispatch path before it runs the interceptors, so the first key after the loss was still lost.
- `on_next_frame` from `render`: it adds a callback and a frame request on every render, a cost on every frame to catch a rare event.
- A fix in each place that closes a box (`branches.rs` has rename, create, and delete prompts with several close paths): many places, and the next inline box would bring the bug back.

Why the dialog guard: with a dialog open the focus belongs to the dialog, and the settings-screen spec requires that `ctrl-w` and `ctrl-t` do nothing then. No known case loses the focus inside an open dialog, so the guard is not exercised by a check; it is one condition that keeps the rule safe.

### Test seam
There is no pure function to test: the rule is a hook on the state of the window. The app has no gpui test harness (no `test-support` feature), and adding one for one hook is more code than the fix. So the check is by hand with real keys on the debug exe (prove-it-works), the same way as the other key checks of the app. The red state was shown first: before the fix, `ctrl-tab` and `ctrl-,` did nothing after a click on `Cancel`.

## Risks

- gpui guards against a loop: it tracks only the focus moves that are not caused by the listeners. If the restore target is never in the frame the focus stays lost, the same as before the change.
- While a dialog closes (the exit animation), `has_active_dialog` is already false. If the dialog held the focus, the window is blurred and this listener moves the focus to the tab; gpui-component restores the saved handle at the end. During the animation the Window keys act on the tabs under the dialog. This is better than a dead window and was not checked by hand.
