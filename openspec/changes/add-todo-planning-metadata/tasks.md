## 1. Data model and API

- [x] 1.1 Add schema support for `due_date` and `priority`, including migration coverage for existing todos
- [x] 1.2 Extend Rust todo models, validation, and database queries to read and write planning metadata
- [x] 1.3 Update todo API contracts and integration tests for create, edit, and list behavior with planning metadata

## 2. Frontend planning experience

- [x] 2.1 Extend create and edit flows so due date and priority can be set and changed from the existing Todo page
- [x] 2.2 Render due-date and priority cues in the list, including meaningful overdue treatment
- [x] 2.3 Apply deterministic list ordering based on completion state, due-date urgency, priority, and recency

## 3. Verification and OpenSpec alignment

- [x] 3.1 Extend frontend tests to cover planning metadata entry, display, and ordering behavior
- [x] 3.2 Run project verification for the change scope, including `cargo test`, `npm test -- --run`, and `npm run build`
- [x] 3.3 Validate the change with `openspec validate add-todo-planning-metadata`
