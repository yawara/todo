## ADDED Requirements

### Requirement: System records recent reversible todo actions
The system SHALL persist recent reversible Todo actions so the latest supported mutation can be explained to the user and undone safely.

#### Scenario: Delete action is recorded
- **WHEN** the user deletes a todo item
- **THEN** the system stores a history record that contains enough information to restore that todo item

#### Scenario: Bulk action is recorded
- **WHEN** the user clears completed todos or toggles all todos
- **THEN** the system stores a history record that contains enough information to reverse the affected todo-state changes

### Requirement: User can review recent todo history
The system SHALL present recent Todo action history in the application so the user can understand what changed recently.

#### Scenario: Recent history is shown after a mutation
- **WHEN** the user completes a supported Todo action
- **THEN** the system displays that action in the recent-history surface

#### Scenario: History survives reload
- **WHEN** the user reloads the Todo page after supported actions have been recorded
- **THEN** the system displays the persisted recent-history entries

### Requirement: User can undo the latest eligible todo action
The system SHALL allow the user to undo the latest eligible recorded Todo action and SHALL reject undo attempts for older or no-longer-eligible history entries.

#### Scenario: Latest delete is undone
- **WHEN** the latest eligible history entry represents a deleted todo and the user invokes undo for that entry
- **THEN** the system restores the deleted todo item and marks that history entry as undone

#### Scenario: Older action cannot be selectively undone
- **WHEN** the user attempts to undo a history entry that is not the latest eligible action
- **THEN** the system rejects the request instead of applying an out-of-order rollback
