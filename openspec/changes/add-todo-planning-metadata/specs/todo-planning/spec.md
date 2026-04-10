## ADDED Requirements

### Requirement: User can assign planning metadata to a todo
The system SHALL allow the user to set an optional due date and a priority of `low`, `medium`, or `high` when creating or editing a todo item.

#### Scenario: Todo is created with planning metadata
- **WHEN** the user submits a new todo with a title, a due date, and a valid priority
- **THEN** the system persists the todo with that due date and priority

#### Scenario: Todo is created without a due date
- **WHEN** the user submits a new todo with a title and a valid priority but no due date
- **THEN** the system persists the todo without a due date

#### Scenario: Todo planning metadata is edited
- **WHEN** the user updates the due date or priority of an existing todo item
- **THEN** the system persists the new planning metadata and displays the updated values

### Requirement: User can see planning cues in the todo list
The system SHALL display each todo item's due-date and priority state in the todo list so the user can distinguish urgent work from unscheduled work at a glance.

#### Scenario: Overdue todo is visually distinct
- **WHEN** the Todo page displays an active todo whose due date is earlier than the current day
- **THEN** the system marks that todo as overdue in the rendered list

#### Scenario: Undated todo remains valid
- **WHEN** the Todo page displays a todo without a due date
- **THEN** the system renders the todo without requiring a date-specific cue

### Requirement: Todo list ordering reflects planning urgency
The system SHALL order todos so active items appear before completed items, and items in the same completion state are sorted by due-date urgency, then priority, then recency.

#### Scenario: Earlier due date sorts ahead of later work
- **WHEN** two active todos have different due dates
- **THEN** the todo with the earlier due date appears first in the list

#### Scenario: Higher priority breaks ties
- **WHEN** two todos in the same completion state have the same due-date urgency and different priorities
- **THEN** the higher-priority todo appears first in the list
