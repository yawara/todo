## ADDED Requirements

### Requirement: User can see remaining active todo count
The system SHALL display the number of active todo items remaining in the current persisted list.

#### Scenario: Remaining count reflects active todos
- **WHEN** the Todo page displays a mix of active and completed todo items
- **THEN** the system displays the count of items whose completion state is active

### Requirement: User can clear completed todo items
The system SHALL allow the user to remove all completed todo items in one action without deleting active todo items.

#### Scenario: Completed todos are cleared in bulk
- **WHEN** the user invokes the clear-completed action and completed todo items exist
- **THEN** the system deletes all completed todo items from persistent storage and leaves active todo items unchanged

#### Scenario: Clear-completed action is unavailable when nothing is completed
- **WHEN** the current todo list contains no completed todo items
- **THEN** the system does not present a destructive clear-completed action as available work

### Requirement: User can toggle completion state for all todo items
The system SHALL allow the user to change the completion state of the full todo list in one action.

#### Scenario: Toggle-all completes all todos
- **WHEN** the user invokes the bulk completion control while at least one todo item is active
- **THEN** the system marks every persisted todo item as completed

#### Scenario: Toggle-all reactivates all todos
- **WHEN** the user invokes the bulk completion control while every todo item is completed
- **THEN** the system marks every persisted todo item as active

## MODIFIED Requirements

### Requirement: User can update and complete a todo item
The system SHALL allow the user to update an existing todo item's title and toggle whether the item is completed, and edit mode SHALL support standard keyboard and focus interactions.

#### Scenario: Todo title is edited
- **WHEN** the user changes the title of an existing todo item and saves the change
- **THEN** the system persists the updated title and displays the new value

#### Scenario: Todo completion is toggled
- **WHEN** the user marks an existing todo item as completed or active
- **THEN** the system persists the new completion state and displays the updated status

#### Scenario: Enter saves a valid todo edit
- **WHEN** the user is editing a todo title, enters a non-empty value, and confirms with the Enter key
- **THEN** the system persists the updated title and exits edit mode

#### Scenario: Escape cancels an in-progress todo edit
- **WHEN** the user is editing a todo title and presses the Escape key before saving
- **THEN** the system discards the unsaved title change and exits edit mode with the previous persisted title still shown

#### Scenario: Cancel suppresses blur-save for the same edit
- **WHEN** the user cancels an in-progress todo edit with Escape or an explicit cancel action and the edit input loses focus as part of that cancellation
- **THEN** the system does not persist the in-progress value and continues to show the previous persisted title

#### Scenario: Blur saves a valid todo edit
- **WHEN** the user is editing a todo title, enters a non-empty value, and the edit input loses focus
- **THEN** the system persists the updated title and exits edit mode

### Requirement: User can filter todos by status
The system SHALL allow the user to filter the visible todo list by all items, active items, or completed items, and the selected filter SHALL be restored from browser state when the page is revisited.

#### Scenario: Active filter shows only incomplete items
- **WHEN** the user selects the active filter
- **THEN** the system displays only todo items that are not completed

#### Scenario: Completed filter shows only completed items
- **WHEN** the user selects the completed filter
- **THEN** the system displays only todo items that are completed

#### Scenario: All filter restores the full list
- **WHEN** the user selects the all filter
- **THEN** the system displays all todo items regardless of completion state

#### Scenario: Filter selection is restored from browser state
- **WHEN** the user reloads the Todo page or revisits it with a previously selected filter encoded in browser state
- **THEN** the system restores that filter as the active view and displays the matching todo subset
