## MODIFIED Requirements

### Requirement: Remote commands show a busy state and never wait at a terminal
While a remote command runs, the system SHALL disable the two remote buttons that do not run it, SHALL show which command runs, and SHALL NOT start staging, commit, or checkout. The button of the running command SHALL read `Cancel` and SHALL stay enabled. The system SHALL NOT let a remote command wait for input at a terminal. When Git needs a password it cannot get, the command SHALL fail and the app SHALL show the message of Git.

#### Scenario: A command runs
- **WHEN** the user presses `Fetch` and the remote answers slowly
- **THEN** the `Pull` and `Push` buttons are disabled, the `Fetch` button reads `Cancel`, a label shows that a fetch runs, and the window stays responsive

#### Scenario: A password is missing
- **WHEN** a remote needs a password and no credential helper can supply it
- **THEN** the command ends within a few seconds, and the app shows the message of Git

## ADDED Requirements

### Requirement: A running remote command can be cancelled
The system SHALL end a running Fetch, Pull, or Push, with the processes that it started, when the user presses its `Cancel` button, and SHALL show `Cancelled` in the result line. The system SHALL end a running remote command when its tab closes. A cancel that comes after the command ended SHALL NOT change the result. After a cancelled Fetch or Pull the system SHALL reload the history and the branch list.

#### Scenario: The user cancels a fetch
- **WHEN** a fetch waits for a remote that does not answer and the user presses `Cancel`
- **THEN** the Git process ends, the result line shows `Cancelled`, and all three buttons work again

#### Scenario: A cancelled fetch reloads
- **WHEN** the user cancels a fetch
- **THEN** the history and the branch list reload

#### Scenario: The tab closes
- **WHEN** a fetch runs and the user closes its tab
- **THEN** the Git process ends

#### Scenario: The command ended first
- **WHEN** the command ends on its own just before the user presses `Cancel`
- **THEN** the result line shows the result of the command
