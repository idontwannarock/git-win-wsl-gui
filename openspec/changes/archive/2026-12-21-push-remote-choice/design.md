## Context

`push` ran `rev-parse @{u}`; without an upstream it ran `push --set-upstream origin HEAD`.

## Decisions

- Split the decision from the command. `plan_push` returns `PushPlan::{Upstream, To(remote), Choose(remotes)}` and fails with a plain message when there is no remote. `push_upstream` and `push_to` run the command. Principle: type-system-discipline, the app cannot push without a plan, and the plan is testable on real repositories.
- `origin` first, the others sorted by name: one rule for the order (`order_remotes`).
- The choice is a line in the place of the result line, not a modal: the rules of the roadmap say to confirm in the inline box and keep the panels clean. `GraphState.push_choice: Option<Vec<String>>` holds the names; `start_action_after` clears it, so any other action closes it, and `Cancel` clears it.
- A plan that needs a choice ends the action with no result line and no reload; a chosen push runs as a normal `Pushing...` action.
- The remote list is read at the press of `Push`, not cached.
- The push to an upstream stays one extra `rev-parse` process, as before.

## Risks

- The plan and the push are two steps; a remote removed between them makes the push fail with the message of Git. Accepted.
- The choice line stays until the user acts. Accepted: it is one line and `Cancel` closes it.
