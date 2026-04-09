## 1. Project Setup

- [x] 1.1 Create the Rust application scaffold with `actix-web`, `sqlx`, and SQLite configuration
- [x] 1.2 Create the React + TypeScript frontend scaffold and establish the frontend build output directory
- [x] 1.3 Define shared local development configuration so the frontend can call the Rust API during development

## 2. Persistence and API

- [x] 2.1 Add the SQLite schema and database initialization for the `todos` table
- [x] 2.2 Implement database access for listing, creating, updating, toggling, and deleting todos
- [x] 2.3 Add `actix-web` API routes for Todo CRUD operations under `/api`
- [x] 2.4 Add request validation and error handling for invalid todo input and missing records

## 3. Frontend Todo Experience

- [x] 3.1 Implement the single-page Todo UI for loading and rendering persisted todos
- [x] 3.2 Implement todo creation and deletion flows in the React frontend
- [x] 3.3 Implement title editing and completion toggle flows in the React frontend
- [x] 3.4 Implement `all`, `active`, and `completed` filtering plus the empty-state view

## 4. Build Integration and Verification

- [x] 4.1 Configure the Rust server to serve the built frontend static files and keep `/api/*` routed to JSON handlers
- [x] 4.2 Verify the production build flow from frontend bundle generation through Rust static asset serving
- [x] 4.3 Add or run verification for core Todo behavior, including persistence across server restart and filter behavior
