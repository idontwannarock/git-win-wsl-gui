## Context

`Branch` holds `upstream` and `ahead_behind` from `git status --porcelain=v2 --branch`. The amend toggle and the commit box live in `working.rs`.

## Decisions

### D1. Pushed means: the branch is 0 commits ahead of its upstream

If the branch is 0 commits ahead of its upstream, the head commit is an ancestor of the upstream, so it is pushed. If the branch is ahead, the head commit is one of the unpushed commits. Git prints the counts only when the branch has a commit and an upstream, so `head_is_pushed` tests the counts alone (the design lens found that tests on `oid` and `upstream` repeated that rule). No new Git call is needed (principle: laziness-protocol). A branch without upstream, or whose upstream is gone, has no counts, so it gets no warning. The app cannot tell whether another remote holds the commit.

### D2. A warning line, not a confirmation step

The user already chose amend with a toggle. A second question adds a step and new state. The warning is a pure function of the branch (principle: model-the-domain; `head_is_pushed` is the one rule), so it appears and disappears with the status refresh, for example after a `Push`.

### D3. The warning moves the lists

The line sits in the commit box. When amend turns on, the lists above get one line shorter (same cause as the commit error line, follow-up 8.34). The user causes this with the toggle, not a background command. It is accepted.

## Risks

- Only the upstream is checked. A commit pushed to another remote or branch gets no warning.
- An upstream that is a local branch (`git branch --track topic main`) also gives counts, so the warning shows for a commit that no remote holds. The status output does not say whether the upstream is local. A fix needs one more Git call per status refresh. It is not done because this setup is rare and the warning does not block anything.
