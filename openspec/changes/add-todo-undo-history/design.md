## Context

The Todo app currently treats every mutation as final. That is acceptable for a minimal CRUD MVP, but it becomes brittle now that the product includes destructive and bulk operations such as delete, clear completed, and toggle-all. Users need a way to recover from mistakes without forcing the codebase into a full audit-log or event-sourced architecture.

This change introduces a deliberately narrow history model: store recent reversible actions, surface them in the UI, and allow undo of the latest eligible action. That is enough to make the app safer while keeping data and API complexity under control.

## Goals / Non-Goals

**Goals:**
- Persist enough action context to reverse the latest supported Todo mutation safely.
- Show recent history in a way that helps the user understand what changed.
- Keep undo semantics deterministic for single-user local use.
- Avoid forcing the existing Todo CRUD paths into an event-sourcing rewrite.

**Non-Goals:**
- Full audit logging for every field transition forever
- Redo support or arbitrary rollback to older points in time
- Multi-user conflict resolution
- General-purpose snapshot restore for the whole database

## Decisions

### Store explicit reversible action records instead of deriving undo from current state

Undo should not depend on guessing what the previous state might have been after subsequent writes. Each supported action will therefore store the minimum pre-change and post-change payload needed to reverse it deterministically.

Alternatives considered:
- Reconstruct old state from current rows: rejected because deletes and bulk operations lose too much information.
- Full event sourcing: rejected because it is too large a leap for the current application.

### Keep undo eligibility linear and bounded

The system will allow undo of the latest eligible history record and expose recent history primarily as a user-facing explanation surface. Older actions remain visible, but undo does not need to support branching or selective rollback of stale entries in v1.

Alternatives considered:
- Allow undo of any history entry: rejected because it creates conflict rules once newer actions touch the same todos.

### Introduce a dedicated history API surface

History is conceptually different from Todo CRUD. A small API surface such as list-history and undo-history-action keeps the reversal contract explicit and avoids overloading existing `/api/todos` routes with special behavior.

Alternatives considered:
- Add a generic `/api/todos/undo` endpoint without history IDs: rejected because it hides what is being undone and makes the UI harder to explain.

### Scope supported actions to the most valuable Todo mutations

The first version should support create, title edit, completion toggle, delete, clear completed, and toggle-all. These actions cover the main risky or high-frequency operations without requiring every possible future mutation on day one.

Alternatives considered:
- Support only delete and clear-completed: rejected because it would leave common accidental toggles and edits irreversible.

## Risks / Trade-offs

- [Action payloads may become stale if future Todo fields are added] -> Store structured snapshots and treat history schema as versioned application data.
- [Undo semantics can become confusing if older items appear undoable] -> Make only the latest eligible action undoable in the interface and API contract.
- [Bulk-action reversal can be large] -> Bound history to recent actions and store only the necessary snapshots for supported operations.
- [History persistence adds write amplification] -> Accept the extra writes because the app is single-user and SQLite-backed.

## Migration Plan

Add a new history table and wire Todo mutation flows to write action records transactionally with the state change they describe. Existing todos require no content migration. Rollback remains feasible before archive by removing the history table and reversal paths together.

## Open Questions

- Should the UI show only the latest undoable action by default, with the rest behind an expandable history list?
- Should undo of a create action remove the created todo even if the user has already navigated to a filtered view where it is hidden?
