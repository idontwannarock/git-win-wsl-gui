## Context

`Shell::render` puts the `on_action` handlers of the region `Window` on its root div, which tracks `Shell.focus`. gpui builds the dispatch path from the focused element up to the root. When the focused element is not in the rendered frame, the path is the root node only, and the handlers do not run.

The focused element is not always dropped. In the repro, the rename box of the branch list is removed, but its input state is still alive, so `window.focused(cx)` is `Some` and `FocusHandle::contains_focused` is the only test that sees the loss (it reads the rendered frame).

## Decisions

### Use `cx.on_focus_lost` in `Shell`
`Shell::new` registers `cx.on_focus_lost(window, ...)`. gpui calls it at the end of a draw when the focus path of the previous frame was not empty and the path of the new frame is empty. The listener calls `focus_active` (the `RepoView` of the active tab, or `Shell.focus` when there is no tab) unless `window.has_active_dialog(cx)`.

Why this hook (fix-root-causes, minimize-reader-load): it fires for every cause (a prompt box closes, a tab closes, a button is replaced) and costs nothing while the focus is fine. gpui made it for this case ("a workspace refocusing itself").

Tried and dropped:
- A check in `Shell::render`: it runs before the frame is rendered, so it sees the old frame and the removed element still counts as focused. The repro stayed red.
- A keystroke interceptor that refocuses: gpui builds the dispatch path before it runs the interceptors, so the first key after the loss was still lost.
- `on_next_frame` from `render`: it asks for a new frame on every render and would redraw without end.
- A fix in each place that closes a box (`branches.rs` has rename, create, and delete prompts with several close paths): many places, and the next inline box would bring the bug back.

Why the dialog guard: with a dialog open the focus belongs to the dialog. The spec requires that `ctrl-w` and `ctrl-t` do nothing then.

### Test seam
There is no pure function to test: the rule is a hook on the state of the window. The app has no gpui test harness (no `test-support` feature), and adding one for one hook is more code than the fix. So the check is by hand with real keys on the debug exe (prove-it-works), the same way as the other key checks of the app. The red state was shown first: before the fix, `ctrl-tab` and `ctrl-,` did nothing after a click on `Cancel`.

## Risks

- The hook calls `window.focus` and gpui then draws again. gpui guards against a loop (it tracks only the focus moves caused by the listeners). If the target is never in the frame the focus stays lost, the same as before the change.
- Focus after the fix is the `RepoView`, not the list that had it. `Tab` moves into the lists. A restore of the exact previous element is not done (no state to keep).
