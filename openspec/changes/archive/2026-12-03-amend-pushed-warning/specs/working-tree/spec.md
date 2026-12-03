## ADDED Requirements

### Requirement: Warn before amending a pushed commit
The system SHALL show a warning line in the commit box while amend is on and the head commit is already in the upstream branch. The head commit SHALL count as pushed when the branch has an upstream and is 0 commits ahead of it. The line SHALL say that the commit is pushed and that `Push` will be refused after the amend. The system SHALL NOT block the amend, and SHALL NOT force a push.

#### Scenario: Amend a pushed commit
- **WHEN** the branch has an upstream, is 0 commits ahead, and the user turns amend on
- **THEN** the commit box shows the warning

#### Scenario: Amend an unpushed commit
- **WHEN** the branch is ahead of its upstream, or has no upstream, and the user turns amend on
- **THEN** the commit box shows no warning

#### Scenario: Amend is off
- **WHEN** the head commit is pushed and amend is off
- **THEN** the commit box shows no warning
