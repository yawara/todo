## Purpose

Define the baseline behavior for a single-user personal todo web application with persisted CRUD operations, status filtering, and Rust-served frontend assets.

## Requirements

### Requirement: User can view persisted todo items
The system SHALL display the current set of todo items stored for the single user when the Todo page loads.

#### Scenario: Todos are shown on page load
- **WHEN** the user opens the Todo application and persisted todo items exist
- **THEN** the system displays those todo items in the list

#### Scenario: Empty state is shown when no todos exist
- **WHEN** the user opens the Todo application and no todo items exist
- **THEN** the system displays an empty state instead of a populated list

### Requirement: User can create a todo item
The system SHALL allow the user to create a new todo item by submitting a title from the web interface, and the created item MUST be persisted.

#### Scenario: Todo is created successfully
- **WHEN** the user submits a non-empty todo title
- **THEN** the system creates a new persisted todo item and displays it in the list

#### Scenario: Empty todo titles are rejected
- **WHEN** the user attempts to submit an empty todo title
- **THEN** the system does not create a todo item

### Requirement: User can update and complete a todo item
The system SHALL allow the user to update an existing todo item's title and toggle whether the item is completed.

#### Scenario: Todo title is edited
- **WHEN** the user changes the title of an existing todo item and saves the change
- **THEN** the system persists the updated title and displays the new value

#### Scenario: Todo completion is toggled
- **WHEN** the user marks an existing todo item as completed or active
- **THEN** the system persists the new completion state and displays the updated status

### Requirement: User can delete a todo item
The system SHALL allow the user to remove an existing todo item from the application.

#### Scenario: Todo is deleted
- **WHEN** the user deletes an existing todo item
- **THEN** the system removes the item from persistent storage and no longer displays it in the list

### Requirement: User can filter todos by status
The system SHALL allow the user to filter the visible todo list by all items, active items, or completed items.

#### Scenario: Active filter shows only incomplete items
- **WHEN** the user selects the active filter
- **THEN** the system displays only todo items that are not completed

#### Scenario: Completed filter shows only completed items
- **WHEN** the user selects the completed filter
- **THEN** the system displays only todo items that are completed

#### Scenario: All filter restores the full list
- **WHEN** the user selects the all filter
- **THEN** the system displays all todo items regardless of completion state

### Requirement: Rust server serves the Todo application and API
The system SHALL expose HTTP API endpoints for todo operations and SHALL serve the built frontend static files from the Rust server.

#### Scenario: Frontend assets are served by the backend
- **WHEN** the user requests the application root path
- **THEN** the Rust server responds with the frontend application

#### Scenario: Todo API is available under API routes
- **WHEN** the frontend sends a todo operation request to the API
- **THEN** the Rust server handles the request without conflicting with static asset routes
