## Context

The current application already satisfies the baseline personal todo MVP: persisted CRUD operations, status filtering, and backend-served frontend assets. The requested first-stage enhancement keeps that same single-user, one-page product shape, but raises it closer to the interaction model users expect from a standard todo app by adding bulk controls, remaining-work visibility, standard edit flows, and browser-level filter persistence.

The current backend exposes per-item CRUD endpoints under `/api/todos`, and the frontend keeps filter state only in React component state. The new features span both frontend and backend behavior, but they do not require a richer task model or a database schema expansion.

## Goals / Non-Goals

**Goals:**
- Add standard todo controls without changing the application's small single-user scope.
- Support bulk completion toggling and clearing completed items through explicit backend-backed operations.
- Expose an always-visible remaining active count derived from the persisted todo list.
- Make inline editing feel more standard with keyboard and focus-driven save or cancel behavior.
- Persist filter selection in the browser so the selected view survives refreshes and direct revisits.

**Non-Goals:**
- Adding due dates, priorities, notes, tags, projects, or any richer task metadata.
- Introducing multi-page routing or a larger client-side state architecture.
- Changing authentication, storage backend, or deployment shape.
- Reworking the current visual design beyond the controls needed for these workflows.

## Decisions

### Keep the existing todo data model unchanged

The current `Todo` shape already contains everything needed for first-stage standard workflows: `title` for editing and `completed` for filtering, counting, bulk completion, and clearing completed items. No schema or migration changes are needed.

Alternatives considered:
- Add fields such as `order` or `archived`: rejected because they are unrelated to the requested first-stage scope.
- Add a server-maintained remaining-count field: rejected because it duplicates data already derivable from persisted todos.

### Add collection-level API operations for bulk workflows

Bulk operations should be handled by dedicated backend endpoints instead of issuing one request per todo from the browser. The design should add a collection-level completion endpoint and a completed-items deletion endpoint so the frontend can trigger standard controls with atomic, testable server behavior.

Recommended shape:
- `PATCH /api/todos` with payload `{ "completed": boolean }`, which validates that `completed` is present and returns the updated `Todo[]`
- `DELETE /api/todos/completed`, which removes completed items and returns `204 No Content`

Frontend reconciliation rule:
- After `PATCH /api/todos`, replace local todo state with the returned list
- After `DELETE /api/todos/completed`, either prune completed items locally or refetch immediately, but do not leave stale completed items rendered

Alternatives considered:
- Fan out existing per-item `PATCH` and `DELETE` requests from the frontend: rejected because it produces unnecessary request volume, partial-failure edge cases, and harder-to-test behavior.
- Introduce RPC-style endpoints such as `/api/todos/toggle-all`: rejected because collection-level REST routes communicate intent more cleanly.

### Compute remaining active count on the frontend from the loaded todo list

The active-item count should be derived from the same todo list already loaded for rendering. This keeps the API surface small and guarantees the count stays aligned with visible state after create, update, bulk-complete, and clear-completed actions.

Alternatives considered:
- Add a separate count endpoint: rejected because it adds backend surface area for data the client already has.

### Persist the selected filter in the URL hash

The selected filter should be encoded in the browser location hash using a lightweight scheme such as `#/active` and `#/completed`, with the default `all` view represented by the base hash. This keeps persistence browser-native, supports refresh and deep-link behavior, and avoids introducing a full router.

Alternatives considered:
- `localStorage`: rejected because it preserves state across refreshes but does not expose the current view in the URL or support back/forward navigation as naturally.
- Query parameters: rejected because hash-based state is a better fit for a lightweight SPA with no server-side route handling changes.

### Preserve the current validation rule during standard edit interactions

Edit-mode improvements should add autofocused inline editing plus standard interaction rules: Enter saves a valid edit, Escape cancels unsaved changes, and blur commits a valid edit. The existing validation rule that trimmed empty titles are invalid should remain in force; invalid edits should not silently delete the todo.

Cancellation precedence rule:
- Escape or an explicit cancel action SHALL mark the edit as cancelled and suppress blur-save for that same focus transition
- Blur-save SHALL only commit when edit mode is still active and the current value is valid

Alternatives considered:
- Delete a todo when the edited title becomes empty: rejected because it changes the current domain rule and makes validation behavior less predictable.
- Keep save and cancel button-only editing: rejected because it falls short of the standard keyboard-friendly todo workflow this change is meant to provide.

## Risks / Trade-offs

- [Bulk endpoints increase API surface] -> Keep them narrowly scoped to completion updates and completed-item deletion, and cover them with backend integration tests.
- [Hash-based filter persistence adds browser-state coupling] -> Limit hash handling to the three existing filter values and default safely to `all` for unknown hashes.
- [Blur-to-save can produce surprising writes] -> Pair it with explicit Escape cancel behavior and reuse the current title validation so invalid edits are rejected consistently.
- [No schema change means no ordering control] -> Accept this for the current phase because bulk workflows and edit interactions do not require custom item ordering.

## Migration Plan

No database migration is required. Deploy the frontend and backend changes together so the UI controls only appear when the supporting bulk endpoints exist. If rollback is needed, revert the frontend and backend code together to return to the existing MVP behavior.

## Open Questions

No blocking open questions remain for this first-stage change. A later phase can decide whether filter persistence should eventually move from hash state to a fuller client-side router if more view state is introduced.
