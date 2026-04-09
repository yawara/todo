import { FormEvent, useEffect, useState } from "react";
import { createTodo, deleteTodo, fetchTodos, updateTodo } from "./api";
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

export default function App() {
  const [todos, setTodos] = useState<Todo[]>([]);
  const [newTitle, setNewTitle] = useState("");
  const [filter, setFilter] = useState<TodoFilter>("all");
  const [loading, setLoading] = useState(true);
  const [submitting, setSubmitting] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [editingId, setEditingId] = useState<number | null>(null);
  const [editingTitle, setEditingTitle] = useState("");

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

  const visibleTodos = getVisibleTodos(todos, filter);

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
        setEditingId(null);
        setEditingTitle("");
      }
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  function startEditing(todo: Todo) {
    setEditingId(todo.id);
    setEditingTitle(todo.title);
  }

  function cancelEditing() {
    setEditingId(null);
    setEditingTitle("");
  }

  async function saveEditing(id: number) {
    setError(null);

    try {
      const updatedTodo = await updateTodo(id, { title: editingTitle });
      mergeTodo(updatedTodo);
      cancelEditing();
    } catch (caughtError) {
      setError(getErrorMessage(caughtError));
    }
  }

  function mergeTodo(updatedTodo: Todo) {
    setTodos((current) =>
      current.map((todo) => (todo.id === updatedTodo.id ? updatedTodo : todo)),
    );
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
              onClick={() => setFilter(candidateFilter)}
            >
              {candidateFilter}
            </button>
          ))}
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
                        value={editingTitle}
                        onChange={(event) => setEditingTitle(event.target.value)}
                        aria-label={`Edit ${todo.title}`}
                      />
                    ) : (
                      <p>{todo.title}</p>
                    )}
                  </div>

                  <div className="actions">
                    {isEditing ? (
                      <>
                        <button type="button" onClick={() => void saveEditing(todo.id)}>
                          Save
                        </button>
                        <button type="button" className="ghost" onClick={cancelEditing}>
                          Cancel
                        </button>
                      </>
                    ) : (
                      <button type="button" className="ghost" onClick={() => startEditing(todo)}>
                        Edit
                      </button>
                    )}
                    <button type="button" className="danger" onClick={() => void handleDelete(todo.id)}>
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

function getErrorMessage(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }

  return "Something went wrong.";
}
