export type TodoPriority = "low" | "medium" | "high";

export interface Todo {
  id: number;
  title: string;
  completed: boolean;
  priority: TodoPriority;
  due_date: string | null;
  created_at: string;
  updated_at: string;
}

export interface HistorySummary {
  id: number;
  action_type: "create" | "edit" | "toggle" | "delete" | "clear_completed" | "toggle_all";
  occurred_at: string;
  affected_count: number;
  summary: string;
  undone: boolean;
  undoable: boolean;
}

export interface UndoHistoryResponse {
  todos: Todo[];
  history: HistorySummary[];
}

export type TodoFilter = "all" | "active" | "completed";
