## 1. Backend bulk workflow support

- [x] 1.1 Align the collection update contract so `PATCH /api/todos` requires `{ completed: boolean }` and returns the updated `Todo[]`
- [x] 1.2 Align the completed-delete contract so `DELETE /api/todos/completed` removes only completed todos and returns `204 No Content`
- [x] 1.3 Extend Rust integration tests to cover bulk completion, clearing completed items, and regression coverage for the existing CRUD API contract

## 2. Frontend standard todo interactions

- [x] 2.1 Update the todo page UI to show the remaining active count and expose bulk controls only when their actions are meaningful
- [x] 2.2 Wire the frontend to the new bulk workflow endpoints and keep rendered todo state in sync after toggle-all and clear-completed actions
- [x] 2.3 Persist the selected filter in the URL hash and hydrate filter state from browser location on initial load and navigation changes
- [x] 2.4 Improve edit mode to autofocus the inline input and support Enter-to-save, Escape-to-cancel, and blur-to-save behavior while preserving current validation rules and suppressing blur-save after cancellation

## 3. Verification and OpenSpec alignment

- [x] 3.1 Extend frontend tests to cover remaining-count rendering, filter restoration, bulk controls, and standard edit interactions
- [x] 3.2 Run project verification for the change scope, including `cargo test`, `npm test -- --run`, and `npm run build`
- [x] 3.3 Update this task list as work lands, run the `$openspec-verify-change` alignment workflow for `improve-standard-todo-workflows`, and run `openspec validate improve-standard-todo-workflows` before declaring the change complete
