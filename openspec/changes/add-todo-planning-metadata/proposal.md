## Why

The current Todo app can track whether work exists, but it still cannot help the user decide what to do next. Adding lightweight planning metadata now makes the app meaningfully more useful without pulling it into projects, reminders, or team workflow complexity.

## What Changes

- Add optional due dates to todo items so work can be scheduled without requiring a calendar feature.
- Add priority to todo items so the user can distinguish urgent work from background work.
- Show due-date and priority cues in the todo list, including clearer treatment for overdue items.
- Order todos using planning signals so the list surfaces the most actionable work first.
- Extend create and edit flows so planning metadata can be set and updated alongside the title.

## Capabilities

### New Capabilities
- `todo-planning`: Assign, display, and use due dates and priority metadata to make a personal todo list easier to plan from

### Modified Capabilities

None.

## Impact

- SQLite schema and Rust data model for richer todo fields
- Todo API request and response shapes for create, update, and list flows
- Frontend create/edit forms, list rendering, and sorting behavior
- Frontend and backend verification for due-date, priority, and ordering rules
