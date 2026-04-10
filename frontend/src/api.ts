import type { HistorySummary, Todo, UndoHistoryResponse } from "./types";

async function parseResponse<T>(response: Response): Promise<T> {
  if (!response.ok) {
    let message = "Request failed.";
    try {
      const body = (await response.json()) as { error?: string };
      if (body.error) {
        message = body.error;
      }
    } catch {
      // Ignore JSON parsing errors and keep the fallback message.
    }

    throw new Error(message);
  }

  if (response.status === 204) {
    return undefined as T;
  }

  return (await response.json()) as T;
}

export async function fetchTodos(): Promise<Todo[]> {
  const response = await fetch("/api/todos");
  return parseResponse<Todo[]>(response);
}

export async function createTodo(payload: {
  title: string;
  priority: Todo["priority"];
  due_date?: string;
}): Promise<Todo> {
  const response = await fetch("/api/todos", {
    method: "POST",
    headers: {
      "Content-Type": "application/json"
    },
    body: JSON.stringify(payload)
  });
  return parseResponse<Todo>(response);
}

export async function updateTodo(
  id: number,
  payload: Partial<Pick<Todo, "title" | "completed" | "priority">> & {
    due_date?: string | null;
  },
): Promise<Todo> {
  const response = await fetch(`/api/todos/${id}`, {
    method: "PATCH",
    headers: {
      "Content-Type": "application/json"
    },
    body: JSON.stringify(payload)
  });
  return parseResponse<Todo>(response);
}

export async function updateAllTodos(payload: {
  completed: boolean;
}): Promise<Todo[]> {
  const response = await fetch("/api/todos", {
    method: "PATCH",
    headers: {
      "Content-Type": "application/json"
    },
    body: JSON.stringify(payload)
  });
  return parseResponse<Todo[]>(response);
}

export async function deleteTodo(id: number): Promise<void> {
  const response = await fetch(`/api/todos/${id}`, {
    method: "DELETE"
  });
  await parseResponse<void>(response);
}

export async function clearCompletedTodos(): Promise<void> {
  const response = await fetch("/api/todos/completed", {
    method: "DELETE"
  });
  await parseResponse<void>(response);
}

export async function fetchHistory(): Promise<HistorySummary[]> {
  const response = await fetch("/api/history");
  return parseResponse<HistorySummary[]>(response);
}

export async function undoHistory(id: number): Promise<UndoHistoryResponse> {
  const response = await fetch(`/api/history/${id}/undo`, {
    method: "POST"
  });
  return parseResponse<UndoHistoryResponse>(response);
}
