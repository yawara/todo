## Why

The current Todo app has gained more bulk and edit operations, but those actions remain irreversible once submitted. Adding a lightweight history and undo model now makes the interface safer to use and opens a cleaner path to richer workflow features later without committing to full event sourcing.

## What Changes

- Record recent reversible Todo actions in persistent history.
- Show recent Todo actions in the interface so the user can understand what just changed.
- Allow the user to undo the latest eligible Todo action.
- Support undo for the first wave of high-value operations, including create, edit, toggle, delete, clear completed, and toggle-all.
- Keep the history model intentionally bounded and linear: no redo stacks, branching rollback, or arbitrary time travel.

## Capabilities

### New Capabilities
- `todo-history`: Record recent Todo actions and allow the latest reversible action to be undone safely

### Modified Capabilities

None.

## Impact

- SQLite schema for recent action records and undo bookkeeping
- Rust API and reversal logic for supported Todo actions
- Frontend status surfaces for recent history and last-action undo
- Test coverage for action logging, reversal correctness, and unsupported undo cases
