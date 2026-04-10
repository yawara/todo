## Context

The current application stores only `title`, `completed`, and timestamps, which keeps CRUD simple but leaves the list flat. Users can collect tasks, yet the product offers no first-class way to express urgency or timing, so the list becomes harder to act from as it grows.

This change introduces only the smallest planning metadata that materially improves daily use: optional due dates and a small priority scale. The existing single-user scope, one-page UI, and Rust + SQLite architecture stay intact.

## Goals / Non-Goals

**Goals:**
- Let the user assign due dates and priority without leaving the existing Todo workflow.
- Surface overdue and near-term work directly in the list.
- Use planning metadata to produce a more actionable default ordering.
- Preserve the app's intentionally local and single-user character.

**Non-Goals:**
- Calendar integrations, reminders, or notifications
- Recurring tasks or dependencies between todos
- Tags, projects, or nested task hierarchies
- Complex query language or saved views

## Decisions

### Extend the existing todo record instead of adding a separate planning table

`due_date` and `priority` belong to the todo itself and are needed in nearly every read path. Keeping them on the `todos` table avoids unnecessary joins and keeps the API payloads straightforward.

Alternatives considered:
- Separate planning metadata table: rejected because the data is one-to-one and would add structural complexity without clear benefit.

### Use nullable `due_date` and a fixed three-level priority enum

The design will treat due date as optional and priority as one of `low`, `medium`, or `high`. Existing todos can safely migrate by defaulting priority to `medium` and leaving due date empty.

Alternatives considered:
- Make due date mandatory: rejected because many personal todos are intentionally unscheduled.
- Allow arbitrary numeric priority: rejected because it complicates UI and sorting semantics for little product gain.

### Keep planning metadata inside the existing create and edit surfaces

The current app already has create and inline edit flows. This change should extend those flows rather than introduce a separate detail drawer or secondary page.

Alternatives considered:
- Separate metadata editor: rejected because it would overcomplicate a one-page todo app.

### Sort by completion state first, then by planning urgency

The default list order should remain understandable at a glance. Active todos will stay ahead of completed todos. Within the same completion bucket, due-date urgency should sort ahead of priority, then recency should break ties.

Alternatives considered:
- Priority before due date: rejected because a dated task with an imminent deadline is usually more actionable than an undated task marked high priority.
- Preserve insertion-only ordering: rejected because it would not realize the value of the new metadata.

## Risks / Trade-offs

- [More fields increase form complexity] -> Keep the metadata small and optional, and reuse existing create/edit surfaces.
- [Sorting rules may surprise users if they are too opaque] -> Keep the ordering deterministic and visible through badges and labels.
- [Date handling can drift if time zones leak into a date-only field] -> Model due date as a date-only value and avoid introducing time-of-day semantics.
- [The richer model may encourage follow-on scope like reminders or recurring tasks] -> Explicitly keep those ideas out of this change.

## Migration Plan

Add a schema migration that introduces nullable `due_date` and a constrained `priority` column with a default of `medium`. Existing todos remain valid without user intervention. Rollback is straightforward while the change is not yet archived: remove the new fields and their UI/API wiring together.

## Open Questions

- Should completed todos continue to participate in due-date ordering, or should they collapse to simple recency once finished?
- Should the create form expose full metadata immediately, or should it default to compact controls with optional expansion?
