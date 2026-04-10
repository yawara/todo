## Why

The current Todo app is a stable CRUD MVP, but it still stops short of the controls and interaction patterns users expect from a standard single-page todo app. Adding the first wave of standard workflow features now improves everyday usability without changing the app's intentionally small single-user scope.

## What Changes

- Extend the existing Todo experience with an active-item count so users can understand remaining work at a glance.
- Add a bulk action to clear completed todos in one step.
- Add a bulk completion control to mark all todos completed or return them to active state in one action.
- Improve edit-mode behavior so todo editing feels like a standard todo app, including keyboard-friendly save and cancel flows.
- Preserve the selected filter in the browser so the current view survives refreshes and direct revisits.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `todo-management`: expand the todo workflow requirements to cover bulk completion controls, completed-item clearing, remaining-count visibility, standard edit interactions, and persisted filter state

## Impact

- Frontend todo page layout, controls, and client-side state handling
- Todo API surface for bulk workflow operations if dedicated endpoints are introduced
- Backend data access for bulk completion updates and completed-item deletion
- Frontend and backend tests covering the new workflow expectations
