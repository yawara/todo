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
  fetchTodos,
  updateAllTodos,
  updateTodo
} from "./api";
import type { Todo, TodoFilter } from "./types";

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

const FILTERS: TodoFilter[] = ["all", "active", "completed"];
const FILTER_HASHES: Record<TodoFilter, string> = {
  all: "#/",
  active: "#/active",
  completed: "#/completed"
};

export default function App() {
  const [todos, setTodos] = useState<Todo[]>([]);
  const [newTitle, setNewTitle] = useState("");
  const [filter, setFilter] = useState<TodoFilter>(() => getFilterFromCurrentHash());
  const [loading, setLoading] = useState(true);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [editingTitle, setEditingTitle] = useState("");
  const editingInputRef = useRef<HTMLInputElement | null>(null);
  const blurActionRef = useRef<"save" | "cancel" | "delete" | null>(null);
  const todosRef = useRef<Todo[]>([]);

  todosRef.current = todos;

  useEffect(() => {
    let active = true;

    void (async () => {
      try {
        const nextTodos = await fetchTodos();
        if (active) {
          setTodos(nextTodos);
          setError(null);
        }
      } catch (caughtError) {
        if (active) {
          setError(getErrorMessage(caughtError));
        }
      } finally {
        if (active) {
          setLoading(false);
        }
      }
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
      const createdTodo = await createTodo(newTitle);
      setTodos((current) => [createdTodo, ...current]);
      setNewTitle("");
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    } finally {
      setSubmitting(false);
    }
  }

  async function handleToggle(todo: Todo) {
    setError(null);

    try {
      const updatedTodo = await updateTodo(todo.id, {
        completed: !todo.completed
      });
      mergeTodo(updatedTodo);
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  async function handleDelete(id: number) {
    setError(null);

    try {
      await deleteTodo(id);
      setTodos((current) => current.filter((todo) => todo.id !== id));
      if (editingId === id) {
        cancelEditing();
      }
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  function startEditing(todo: Todo) {
    setError(null);
    blurActionRef.current = null;
    setEditingId(todo.id);
    setEditingTitle(todo.title);
  }

  function cancelEditing() {
    setEditingId(null);
    setEditingTitle("");
  }

  async function saveEditing(id: number, nextTitle = editingTitle) {
    setError(null);

    const normalizedTitle = normalizeTitle(nextTitle);
    if (normalizedTitle === null) {
      setError("Todo title cannot be empty.");
      return;
    }

    try {
      const updatedTodo = await updateTodo(id, { title: normalizedTitle });
      mergeTodo(updatedTodo);
      cancelEditing();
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

  function handleFilterChange(nextFilter: TodoFilter) {
    setFilter(nextFilter);
    const nextHash = FILTER_HASHES[nextFilter];
    if (window.location.hash !== nextHash) {
      window.location.hash = nextHash;
    }
  }

  function handleEditKeyDown(
    event: KeyboardEvent<HTMLInputElement>,
    todo: Todo,
  ) {
    if (event.key === "Enter") {
      event.preventDefault();
      void saveEditing(todo.id, event.currentTarget.value);
      return;
    }

    if (event.key === "Escape") {
      event.preventDefault();
      blurActionRef.current = "cancel";
      cancelEditing();
    }
  }

  function handleEditBlur(event: FocusEvent<HTMLInputElement>, todoId: number) {
    const pendingAction =
      blurActionRef.current ?? getEditAction(event.relatedTarget);

    if (pendingAction !== null) {
      blurActionRef.current = null;
      return;
    }

    void saveEditing(todoId, event.currentTarget.value);
  }

  function markBlurAction(action: "save" | "cancel" | "delete") {
    blurActionRef.current = action;
  }

  function mergeTodo(updatedTodo: Todo) {
    setTodos((current) =>
      current.map((todo) => (todo.id === updatedTodo.id ? updatedTodo : todo)),
    );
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
          <label className="field">
            <span className="field-label">New task</span>
            <input
              name="title"
              value={newTitle}
              onChange={(event) => setNewTitle(event.target.value)}
              placeholder="Write migration"
              autoComplete="off"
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
                <li key={todo.id} className={todo.completed ? "todo done" : "todo"}>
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
                      <input
                        ref={editingInputRef}
                        value={editingTitle}
                        onChange={(event) => setEditingTitle(event.target.value)}
                        onKeyDown={(event) => handleEditKeyDown(event, todo)}
                        onBlur={(event) => handleEditBlur(event, todo.id)}
                        aria-label={`Edit ${todo.title}`}
                      />
                    ) : (
                      <p>{todo.title}</p>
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

function getEditAction(
  relatedTarget: EventTarget | null,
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

function getErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }

  return "Something went wrong.";
}
