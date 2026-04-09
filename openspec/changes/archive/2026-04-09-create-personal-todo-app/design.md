## Context

The repository currently contains OpenSpec scaffolding but no application code. The target product is a minimal personal Todo web app for a single user, with a React + TypeScript frontend and a Rust backend. The application must persist Todo data locally with SQLite, avoid authentication and collaboration concerns, and ship as a simple web service where the Rust server owns both the JSON API and the frontend static asset delivery.

## Goals / Non-Goals

**Goals:**
- Deliver a minimal, usable Todo application with a single-page React frontend.
- Persist todos in SQLite so data survives server restarts.
- Expose a small HTTP API for Todo CRUD operations and completion state updates.
- Serve the built frontend bundle from the Rust server so the deployed app is a single runtime.
- Keep the data model and UI simple enough to extend later without reworking the basic architecture.

**Non-Goals:**
- Multi-user access, authentication, or authorization.
- Real-time collaboration, sync across devices, or background notifications.
- Rich task modeling such as due dates, priorities, tags, notes, or projects.
- Complex frontend routing beyond a single Todo page.
- External service integrations or non-SQLite storage backends.

## Decisions

### Use `actix-web` as the application server

The backend will use `actix-web` for both API routing and static asset serving. This keeps the deployed system to one Rust process and aligns with the requested stack.

Alternatives considered:
- `axum`: rejected because the preferred framework is `actix-web`.
- Separate static file host: rejected because it complicates deployment for no product gain in a single-user local app.

### Use `sqlx` with SQLite for persistence

Todos will be stored in a local SQLite database file and accessed through `sqlx`. This preserves a relational schema, keeps persistence embedded, and supports future schema evolution without moving away from the requested database model.

Alternatives considered:
- `rusqlite`: rejected because `sqlx` better matches the desired async web stack and future migration workflow.
- In-memory storage with export/import: rejected because persistence is a core requirement.

### Keep the Todo model intentionally small

The first version will store only `id`, `title`, `completed`, `created_at`, and `updated_at`. This supports the requested CRUD and filtering flows while avoiding premature modeling of due dates, priorities, and projects.

Alternatives considered:
- Add richer fields now: rejected because it increases UI, API, and migration scope without being part of the requested MVP.

### Use a single-page frontend with API-driven state

The React app will render one Todo page that loads todos from the backend API and applies client-side view state for the active filter (`all`, `active`, `completed`). The server remains the source of truth for persisted todos; the frontend only manages interaction state.

Alternatives considered:
- Server-rendered HTML: rejected because React + TypeScript is an explicit requirement.
- Multi-route SPA structure: rejected because the MVP only needs a single page.

### Serve built frontend assets from the Rust server in production

Development can use separate frontend and backend processes, but the production runtime will serve the compiled frontend bundle from the Rust server. Non-API routes should resolve to the frontend entry point so the app can remain extensible if client routing is added later.

Alternatives considered:
- Keep frontend and backend permanently separate: rejected because a single deployable runtime is simpler for a local personal app.

## Risks / Trade-offs

- [Frontend/backend build integration adds coordination overhead] -> Use a clear build handoff where the frontend produces static assets consumed by the Rust server.
- [SQLite locking can become a bottleneck if write volume grows] -> Accept this for the single-user scope; SQLite is appropriate for the current workload.
- [Serving SPA assets from the backend can introduce path-handling edge cases] -> Reserve `/api/*` for JSON endpoints and treat non-API paths as static or index fallback paths.
- [Minimal data model may require later migrations when new fields are added] -> Include timestamps from the start and keep the schema narrow but migration-friendly.

## Migration Plan

There is no existing application to migrate. Initial delivery consists of introducing the new frontend app, Rust server, SQLite schema, and integration between the frontend build output and backend static file serving. If rollback is needed during development, the change can be reverted by removing the added application code and database file references.

## Open Questions

No blocking open questions remain for the MVP. The next major decisions, if scope expands later, are whether to add richer task metadata and whether to support packaging/distribution beyond local development.
