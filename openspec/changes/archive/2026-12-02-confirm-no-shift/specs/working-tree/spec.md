## ADDED Requirements

### Requirement: Stable layout of the discard question
The system SHALL show a discard question (for a file, for all changes, for untracked files, for a hunk, or for lines) at the bottom of the area of the Unstaged list. The question SHALL NOT move the "Staged" header, the "Unstaged" header, the rows at the top of the lists, or the commit box.

#### Scenario: The question does not move the lists
- **WHEN** the Unstaged list has rows and the user opens any discard question
- **THEN** the "Unstaged" header and every visible row stay at the same place, and only the bottom of the Unstaged list gets shorter

#### Scenario: The question goes away
- **WHEN** the user presses `Cancel` or confirms
- **THEN** the question disappears and the Unstaged list gets its full height back, with no other element moved
