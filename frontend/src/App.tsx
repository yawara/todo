import {
  type FocusEvent,
  type FormEvent,
  type KeyboardEvent,
  useEffect,
  useRef,
  useState
} from "react";
import {
  clearCompletedTodos,
  createTodo,
  deleteTodo,
  fetchHistory,
  fetchTodos,
  undoHistory,
  updateAllTodos,
  updateTodo
} from "./api";
import type { HistorySummary, Todo, TodoFilter, TodoPriority } from "./types";

const FILTERS: TodoFilter[] = ["all", "active", "completed"];
const FILTER_HASHES: Record<TodoFilter, string> = {
  all: "#/",
  active: "#/active",
  completed: "#/completed"
};
const PRIORITY_OPTIONS: TodoPriority[] = ["high", "medium", "low"];

export function getVisibleTodos(todos: Todo[], filter: TodoFilter): Todo[] {
  switch (filter) {
    case "active":
      return todos.filter((todo) => !todo.completed);
    case "completed":
      return todos.filter((todo) => todo.completed);
    default:
      return todos;
  }
}

export default function App() {
  const [todos, setTodos] = useState<Todo[]>([]);
  const [history, setHistory] = useState<HistorySummary[]>([]);
  const [newTitle, setNewTitle] = useState("");
  const [newPriority, setNewPriority] = useState<TodoPriority>("medium");
  const [newDueDate, setNewDueDate] = useState("");
  const [filter, setFilter] = useState<TodoFilter>(() => getFilterFromCurrentHash());
  const [loading, setLoading] = useState(true);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [editingTitle, setEditingTitle] = useState("");
  const [editingPriority, setEditingPriority] = useState<TodoPriority>("medium");
  const [editingDueDate, setEditingDueDate] = useState("");
  const editingInputRef = useRef<HTMLInputElement | null>(null);
  const blurActionRef = useRef<"save" | "cancel" | "delete" | null>(null);
  const todosRef = useRef<Todo[]>([]);

  todosRef.current = todos;

  useEffect(() => {
    let active = true;

    void (async () => {
      const [todosResult, historyResult] = await Promise.allSettled([
        fetchTodos(),
        fetchHistory()
      ]);

      if (!active) {
        return;
      }

      if (todosResult.status === "fulfilled") {
        setTodos(todosResult.value);
      }

      if (historyResult.status === "fulfilled") {
        setHistory(historyResult.value);
      }

      if (todosResult.status === "rejected") {
        setError(getErrorMessage(todosResult.reason));
      } else if (historyResult.status === "rejected") {
        setError("Todos loaded, but recent history failed to load.");
      } else {
        setError(null);
      }

      setLoading(false);
    })();

    return () => {
      active = false;
    };
  }, []);

  useEffect(() => {
    function syncFilterFromHash() {
      setFilter(getFilterFromCurrentHash());
    }

    window.addEventListener("hashchange", syncFilterFromHash);
    return () => {
      window.removeEventListener("hashchange", syncFilterFromHash);
    };
  }, []);

  useEffect(() => {
    if (editingId !== null) {
      editingInputRef.current?.focus();
    }
  }, [editingId]);

  const visibleTodos = getVisibleTodos(todos, filter);
  const activeCount = todos.filter((todo) => !todo.completed).length;
  const completedCount = todos.length - activeCount;
  const allCompleted = todos.length > 0 && activeCount === 0;

  async function handleCreate(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setSubmitting(true);
    setError(null);

    try {
      await createTodo({
        title: newTitle,
        priority: newPriority,
        due_date: normalizeDueDateInput(newDueDate)
      });
      setNewTitle("");
      setNewPriority("medium");
      setNewDueDate("");
      await refreshTodosAndHistory("Todo created, but refreshing the latest data failed.");
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    } finally {
      setSubmitting(false);
    }
  }

  async function handleToggle(todo: Todo) {
    setError(null);

    try {
      await updateTodo(todo.id, {
        completed: !todo.completed
      });
      await refreshTodosAndHistory("Todo updated, but refreshing the latest data failed.");
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  async function handleDelete(id: number) {
    setError(null);

    try {
      await deleteTodo(id);
      if (editingId === id) {
        cancelEditing();
      }
      await refreshTodosAndHistory("Todo deleted, but refreshing the latest data failed.");
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  function startEditing(todo: Todo) {
    setError(null);
    blurActionRef.current = null;
    setEditingId(todo.id);
    setEditingTitle(todo.title);
    setEditingPriority(todo.priority);
    setEditingDueDate(todo.due_date ?? "");
  }

  function cancelEditing() {
    setEditingId(null);
    setEditingTitle("");
    setEditingPriority("medium");
    setEditingDueDate("");
  }

  async function saveEditing(id: number) {
    setError(null);

    const normalizedTitle = normalizeTitle(editingTitle);
    if (normalizedTitle === null) {
      setError("Todo title cannot be empty.");
      return;
    }

    try {
      await updateTodo(id, {
        title: normalizedTitle,
        priority: editingPriority,
        due_date: normalizeDueDateInput(editingDueDate) ?? null
      });
      cancelEditing();
      await refreshTodosAndHistory("Todo updated, but refreshing the latest data failed.");
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  async function handleToggleAll() {
    if (todos.length === 0) {
      return;
    }

    const nextCompleted = !allCompleted;
    setError(null);

    try {
      const updatedTodos = await updateAllTodos({ completed: nextCompleted });
      replaceTodos(updatedTodos);
      await refreshHistory("Todos updated, but loading history failed.");
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  async function handleClearCompleted() {
    if (completedCount === 0) {
      return;
    }

    setError(null);

    try {
      await clearCompletedTodos();
      replaceTodos(todosRef.current.filter((todo) => !todo.completed));
      await refreshHistory("Completed todos were cleared, but loading history failed.");

      try {
        const remainingTodos = await fetchTodos();
        replaceTodos(remainingTodos);
      } catch {
        setError("Completed todos were cleared, but refreshing the list failed.");
      }
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  async function handleUndo(entryId: number) {
    setError(null);

    try {
      const response = await undoHistory(entryId);
      replaceTodos(response.todos);
      setHistory(response.history);
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  function handleFilterChange(nextFilter: TodoFilter) {
    setFilter(nextFilter);
    const nextHash = FILTER_HASHES[nextFilter];
    if (window.location.hash !== nextHash) {
      window.location.hash = nextHash;
    }
  }

  function handleEditKeyDown(
    event: KeyboardEvent<HTMLInputElement | HTMLSelectElement>,
    todoId: number
  ) {
    if (event.key === "Enter") {
      event.preventDefault();
      void saveEditing(todoId);
      return;
    }

    if (event.key === "Escape") {
      event.preventDefault();
      blurActionRef.current = "cancel";
      cancelEditing();
    }
  }

  function handleEditFieldsBlur(
    event: FocusEvent<HTMLDivElement>,
    todoId: number
  ) {
    if (
      event.relatedTarget instanceof Node &&
      event.currentTarget.contains(event.relatedTarget)
    ) {
      return;
    }

    const pendingAction = blurActionRef.current ?? getEditAction(event.relatedTarget);

    if (pendingAction !== null) {
      blurActionRef.current = null;
      return;
    }

    void saveEditing(todoId);
  }

  function markBlurAction(action: "save" | "cancel" | "delete") {
    blurActionRef.current = action;
  }

  async function refreshHistory(failureMessage: string) {
    try {
      setHistory(await fetchHistory());
    } catch {
      setError(failureMessage);
    }
  }

  async function refreshTodosAndHistory(failureMessage: string) {
    const [todosResult, historyResult] = await Promise.allSettled([
      fetchTodos(),
      fetchHistory()
    ]);

    if (todosResult.status === "fulfilled") {
      setTodos(todosResult.value);
    }

    if (historyResult.status === "fulfilled") {
      setHistory(historyResult.value);
    }

    if (todosResult.status === "rejected" || historyResult.status === "rejected") {
      setError(failureMessage);
    }
  }

  function replaceTodos(nextTodos: Todo[]) {
    setTodos(nextTodos);
    if (editingId !== null && nextTodos.every((todo) => todo.id !== editingId)) {
      cancelEditing();
    }
  }

  return (
    <main className="app-shell">
      <section className="panel">
        <header className="panel-header">
          <div>
            <p className="eyebrow">Personal Todo</p>
            <h1>One page. No clutter.</h1>
          </div>
          <p className="supporting-text">
            A local-first task list backed by SQLite and served from Rust.
          </p>
        </header>

        <form className="create-form" onSubmit={handleCreate}>
          <label className="field field-span">
            <span className="field-label">New task</span>
            <input
              name="title"
              value={newTitle}
              onChange={(event) => setNewTitle(event.target.value)}
              placeholder="Write migration"
              autoComplete="off"
            />
          </label>

          <label className="field">
            <span className="field-label">Priority</span>
            <select
              aria-label="Priority"
              value={newPriority}
              onChange={(event) => setNewPriority(event.target.value as TodoPriority)}
            >
              {PRIORITY_OPTIONS.map((priority) => (
                <option key={priority} value={priority}>
                  {formatPriority(priority)}
                </option>
              ))}
            </select>
          </label>

          <label className="field">
            <span className="field-label">Due date</span>
            <input
              aria-label="Due date"
              type="date"
              value={newDueDate}
              onChange={(event) => setNewDueDate(event.target.value)}
            />
          </label>

          <button type="submit" disabled={submitting}>
            {submitting ? "Adding..." : "Add todo"}
          </button>
        </form>

        <div className="toolbar" role="toolbar" aria-label="Todo filters">
          {FILTERS.map((candidateFilter) => (
            <button
              key={candidateFilter}
              type="button"
              className={candidateFilter === filter ? "filter active" : "filter"}
              onClick={() => handleFilterChange(candidateFilter)}
            >
              {candidateFilter}
            </button>
          ))}
        </div>

        <div className="toolbar" role="toolbar" aria-label="Todo bulk actions">
          <p className="supporting-text" aria-live="polite">
            {activeCount} {activeCount === 1 ? "item" : "items"} left
          </p>
          {todos.length > 0 ? (
            <button type="button" className="ghost" onClick={() => void handleToggleAll()}>
              {allCompleted ? "Mark all active" : "Mark all completed"}
            </button>
          ) : null}
          {completedCount > 0 ? (
            <button type="button" className="danger" onClick={() => void handleClearCompleted()}>
              Clear completed
            </button>
          ) : null}
        </div>

        {history.length > 0 ? (
          <section className="history-panel" aria-label="Recent activity">
            <div className="history-header">
              <h2>Recent activity</h2>
              <p className="supporting-text">Only the latest action can be undone.</p>
            </div>

            <ul className="history-list">
              {history.map((entry) => (
                <li key={entry.id} className="history-item">
                  <div>
                    <p>{entry.summary}</p>
                    <span className="history-meta">
                      {entry.affected_count} {entry.affected_count === 1 ? "item" : "items"}
                    </span>
                  </div>

                  <div className="history-actions">
                    {entry.undone ? <span className="badge undone">Undone</span> : null}
                    {entry.undoable ? (
                      <button
                        type="button"
                        className="ghost"
                        onClick={() => void handleUndo(entry.id)}
                      >
                        Undo latest action
                      </button>
                    ) : null}
                  </div>
                </li>
              ))}
            </ul>
          </section>
        ) : null}

        {error ? <p className="error-banner">{error}</p> : null}

        {loading ? <p className="status-message">Loading todos...</p> : null}

        {!loading && visibleTodos.length === 0 ? (
          <section className="empty-state">
            <h2>Nothing here yet.</h2>
            <p>
              Add your first todo, or switch filters if you are looking for an
              item in a different state.
            </p>
          </section>
        ) : null}

        {!loading && visibleTodos.length > 0 ? (
          <ul className="todo-list">
            {visibleTodos.map((todo) => {
              const isEditing = editingId === todo.id;
              return (
                <li
                  key={todo.id}
                  className={isTodoOverdue(todo) ? "todo overdue" : todo.completed ? "todo done" : "todo"}
                >
                  <label className="toggle">
                    <input
                      type="checkbox"
                      checked={todo.completed}
                      onChange={() => void handleToggle(todo)}
                    />
                    <span className="visually-hidden">
                      Toggle completion for {todo.title}
                    </span>
                  </label>

                  <div className="todo-copy">
                    {isEditing ? (
                      <div
                        className="edit-fields"
                        onBlur={(event) => handleEditFieldsBlur(event, todo.id)}
                      >
                        <input
                          ref={editingInputRef}
                          value={editingTitle}
                          onChange={(event) => setEditingTitle(event.target.value)}
                          onKeyDown={(event) => handleEditKeyDown(event, todo.id)}
                          aria-label={`Edit ${todo.title}`}
                        />

                        <div className="edit-grid">
                          <label className="field">
                            <span className="field-label">Priority</span>
                            <select
                              aria-label={`Edit priority for ${todo.title}`}
                              value={editingPriority}
                              onChange={(event) =>
                                setEditingPriority(event.target.value as TodoPriority)
                              }
                              onKeyDown={(event) => handleEditKeyDown(event, todo.id)}
                            >
                              {PRIORITY_OPTIONS.map((priority) => (
                                <option key={priority} value={priority}>
                                  {formatPriority(priority)}
                                </option>
                              ))}
                            </select>
                          </label>

                          <label className="field">
                            <span className="field-label">Due date</span>
                            <input
                              aria-label={`Edit due date for ${todo.title}`}
                              type="date"
                              value={editingDueDate}
                              onChange={(event) => setEditingDueDate(event.target.value)}
                            />
                          </label>
                        </div>
                      </div>
                    ) : (
                      <div className="todo-content">
                        <p>{todo.title}</p>
                        <div className="todo-meta">
                          <span className={`badge priority ${todo.priority}`}>
                            {formatPriority(todo.priority)}
                          </span>
                          {todo.due_date ? (
                            <span className={isTodoOverdue(todo) ? "badge overdue" : "badge due-date"}>
                              {formatDueDateLabel(todo)}
                            </span>
                          ) : null}
                        </div>
                      </div>
                    )}
                  </div>

                  <div className="actions">
                    {isEditing ? (
                      <>
                        <button
                          type="button"
                          data-edit-action="save"
                          onMouseDown={() => markBlurAction("save")}
                          onClick={() => void saveEditing(todo.id)}
                        >
                          Save
                        </button>
                        <button
                          type="button"
                          className="ghost"
                          data-edit-action="cancel"
                          onMouseDown={() => markBlurAction("cancel")}
                          onClick={cancelEditing}
                        >
                          Cancel
                        </button>
                      </>
                    ) : (
                      <button type="button" className="ghost" onClick={() => startEditing(todo)}>
                        Edit
                      </button>
                    )}
                    <button
                      type="button"
                      className="danger"
                      data-edit-action={isEditing ? "delete" : undefined}
                      onMouseDown={isEditing ? () => markBlurAction("delete") : undefined}
                      onClick={() => void handleDelete(todo.id)}
                    >
                      Delete
                    </button>
                  </div>
                </li>
              );
            })}
          </ul>
        ) : null}
      </section>
    </main>
  );
}

function getFilterFromCurrentHash(): TodoFilter {
  if (typeof window === "undefined") {
    return "all";
  }

  return getFilterFromHash(window.location.hash);
}

function getFilterFromHash(hash: string): TodoFilter {
  const normalizedHash = hash.replace(/^#\/?/, "");

  if (normalizedHash === "active") {
    return "active";
  }

  if (normalizedHash === "completed") {
    return "completed";
  }

  return "all";
}

function normalizeTitle(title: string): string | null {
  const trimmedTitle = title.trim();
  return trimmedTitle.length > 0 ? trimmedTitle : null;
}

function normalizeDueDateInput(dueDate: string): string | undefined {
  const trimmedDueDate = dueDate.trim();
  return trimmedDueDate.length > 0 ? trimmedDueDate : undefined;
}

function getEditAction(
  relatedTarget: EventTarget | null
): "save" | "cancel" | "delete" | null {
  if (!(relatedTarget instanceof HTMLElement)) {
    return null;
  }

  const action = relatedTarget.dataset.editAction;
  if (action === "save" || action === "cancel" || action === "delete") {
    return action;
  }

  return null;
}

function formatPriority(priority: TodoPriority): string {
  return `${priority[0].toUpperCase()}${priority.slice(1)}`;
}

function formatDueDateLabel(todo: Todo): string {
  if (!todo.due_date) {
    return "";
  }

  return isTodoOverdue(todo) ? `Overdue: ${todo.due_date}` : `Due ${todo.due_date}`;
}

function isTodoOverdue(todo: Todo): boolean {
  if (todo.completed || !todo.due_date) {
    return false;
  }

  const now = new Date();
  const today = `${now.getFullYear()}-${String(now.getMonth() + 1).padStart(2, "0")}-${String(
    now.getDate()
  ).padStart(2, "0")}`;
  return todo.due_date < today;
}

function getErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }

  return "Something went wrong.";
}
