## 1. History persistence and reversal rules

- [x] 1.1 Add a persistent action-history schema that can store reversible payloads for supported Todo mutations
- [x] 1.2 Update backend Todo mutation flows to write history records transactionally with create, edit, toggle, delete, clear-completed, and toggle-all actions
- [x] 1.3 Add backend undo logic and API coverage for listing recent history and reversing the latest eligible action

## 2. Frontend undo experience

- [x] 2.1 Add a recent-history surface that explains the latest Todo actions to the user
- [x] 2.2 Add an undo control for the latest eligible action and keep the rendered todo list in sync after reversal
- [x] 2.3 Handle unsupported or stale undo attempts with clear user feedback

## 3. Verification and OpenSpec alignment

- [x] 3.1 Extend backend and frontend tests for history recording, action reversal, and latest-only undo semantics
- [x] 3.2 Run project verification for the change scope, including `cargo test`, `npm test -- --run`, and `npm run build`
- [x] 3.3 Validate the change with `openspec validate add-todo-undo-history`
