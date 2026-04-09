## Why

This repository currently has no runnable application, while the desired outcome is a simple personal Todo app that can be used immediately in a browser and retain data across restarts. Building a small single-user web app now establishes a concrete product baseline and a foundation for later enhancements without introducing multi-user or sync complexity up front.

## What Changes

- Add a minimal single-user Todo web application with a React + TypeScript frontend.
- Add a Rust server using `actix-web` to expose the Todo API and serve the built frontend static files.
- Add SQLite-backed persistence using `sqlx` so todos survive process restarts.
- Support core Todo workflows: list todos, create a todo, edit a todo title, toggle completion, delete a todo, and filter by all/active/completed.
- Keep the initial scope intentionally narrow: one page, no authentication, no projects, no due dates, and no collaboration features.

## Capabilities

### New Capabilities
- `todo-management`: Create, view, update, delete, persist, and filter personal todo items in a single-user web application.

### Modified Capabilities

None.

## Impact

- New frontend application code for the Todo UI and build output.
- New Rust backend application code for API routes and static asset serving.
- New SQLite schema and database access layer using `sqlx`.
- New build and runtime integration between the frontend bundle and the Rust server.
