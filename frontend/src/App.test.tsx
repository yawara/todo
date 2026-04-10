import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App, { getVisibleTodos } from "./App";
import type { HistorySummary, Todo } from "./types";

vi.mock("./api", () => ({
  fetchTodos: vi.fn(),
  fetchHistory: vi.fn(),
  createTodo: vi.fn(),
  updateTodo: vi.fn(),
  updateAllTodos: vi.fn(),
  clearCompletedTodos: vi.fn(),
  deleteTodo: vi.fn(),
  undoHistory: vi.fn()
}));

import {
  clearCompletedTodos,
  createTodo,
  fetchHistory,
  fetchTodos,
  undoHistory,
  updateAllTodos,
  updateTodo
} from "./api";

const mockTodos: Todo[] = [
  {
    id: 1,
    title: "Plan feature",
    completed: false,
    priority: "high",
    due_date: "2026-04-11",
    created_at: "2026-04-09 00:00:00",
    updated_at: "2026-04-09 00:00:00"
  },
  {
    id: 2,
    title: "Ship feature",
    completed: true,
    priority: "medium",
    due_date: null,
    created_at: "2026-04-09 00:00:00",
    updated_at: "2026-04-09 00:00:00"
  }
];

const mockHistory: HistorySummary[] = [
  {
    id: 10,
    action_type: "delete",
    occurred_at: "2026-04-10 09:00:00",
    affected_count: 1,
    summary: 'Deleted "Write docs".',
    undone: false,
    undoable: true
  },
  {
    id: 9,
    action_type: "create",
    occurred_at: "2026-04-10 08:59:00",
    affected_count: 1,
    summary: 'Created "Write docs".',
    undone: false,
    undoable: false
  }
];

describe("getVisibleTodos", () => {
  it("filters todos by status", () => {
    expect(getVisibleTodos(mockTodos, "all")).toHaveLength(2);
    expect(getVisibleTodos(mockTodos, "active")).toEqual([mockTodos[0]]);
    expect(getVisibleTodos(mockTodos, "completed")).toEqual([mockTodos[1]]);
  });
});

describe("App", () => {
  beforeEach(() => {
    vi.mocked(fetchTodos).mockResolvedValue(mockTodos);
    vi.mocked(fetchHistory).mockResolvedValue([]);
    window.history.replaceState({}, "", "/");
  });

  afterEach(() => {
    vi.clearAllMocks();
    window.history.replaceState({}, "", "/");
  });

  it("renders an empty state when there are no todos", async () => {
    vi.mocked(fetchTodos).mockResolvedValueOnce([]);
    render(<App />);

    expect(await screen.findByText("Nothing here yet.")).toBeInTheDocument();
  });

  it("creates a todo with planning metadata and renders its cues", async () => {
    const createdTodo: Todo = {
      id: 3,
      title: "Review PR",
      completed: false,
      priority: "low",
      due_date: "2026-04-12",
      created_at: "2026-04-10 00:00:00",
      updated_at: "2026-04-10 00:00:00"
    };
    vi.mocked(fetchTodos).mockResolvedValueOnce([]).mockResolvedValueOnce([createdTodo]);
    vi.mocked(createTodo).mockResolvedValue({
      ...createdTodo
    });
    vi.mocked(fetchHistory).mockResolvedValue([]);

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Nothing here yet.")).toBeInTheDocument();

    await user.type(screen.getByLabelText("New task"), "Review PR");
    await user.selectOptions(screen.getByLabelText("Priority"), "low");
    await user.type(screen.getByLabelText("Due date"), "2026-04-12");
    await user.click(screen.getByRole("button", { name: "Add todo" }));

    await waitFor(() => {
      expect(createTodo).toHaveBeenCalledWith({
        title: "Review PR",
        priority: "low",
        due_date: "2026-04-12"
      });
    });

    expect(await screen.findByText("Review PR")).toBeInTheDocument();
    expect(screen.getAllByText("Low").length).toBeGreaterThan(0);
    expect(screen.getByText("Overdue: 2026-04-12")).toBeInTheDocument();
  });

  it("shows the remaining active count and meaningful bulk controls", async () => {
    vi.mocked(updateAllTodos).mockResolvedValue([
      {
        ...mockTodos[0],
        completed: true
      },
      {
        ...mockTodos[1]
      }
    ]);

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("1 item left")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Mark all completed" })).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Clear completed" })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Mark all completed" }));

    await waitFor(() => {
      expect(updateAllTodos).toHaveBeenCalledWith({ completed: true });
    });

    expect(screen.getByText("0 items left")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Mark all active" })).toBeInTheDocument();
  });

  it("keeps the optimistic clear-completed result if the refresh fails", async () => {
    vi.mocked(fetchTodos)
      .mockResolvedValueOnce(mockTodos)
      .mockRejectedValueOnce(new Error("Refresh failed."));
    vi.mocked(clearCompletedTodos).mockResolvedValue(undefined);

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Plan feature")).toBeInTheDocument();
    expect(screen.getByText("Ship feature")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Clear completed" }));

    await waitFor(() => {
      expect(clearCompletedTodos).toHaveBeenCalled();
    });

    expect(screen.getByText("Plan feature")).toBeInTheDocument();
    expect(screen.queryByText("Ship feature")).not.toBeInTheDocument();
    expect(
      await screen.findByText("Completed todos were cleared, but refreshing the list failed.")
    ).toBeInTheDocument();
  });

  it("restores the filter from the URL hash and responds to hash navigation", async () => {
    window.history.replaceState({}, "", "/#/completed");
    render(<App />);

    expect(await screen.findByText("Ship feature")).toBeInTheDocument();
    expect(screen.queryByText("Plan feature")).not.toBeInTheDocument();

    window.location.hash = "#/active";
    window.dispatchEvent(new HashChangeEvent("hashchange"));

    await waitFor(() => {
      expect(screen.getByText("Plan feature")).toBeInTheDocument();
    });

    expect(screen.queryByText("Ship feature")).not.toBeInTheDocument();
  });

  it("autofocuses edit mode and saves metadata edits", async () => {
    const updatedTodo: Todo = {
      ...mockTodos[0],
      title: "Plan release",
      priority: "low",
      due_date: "2026-04-12"
    };
    vi.mocked(fetchTodos).mockResolvedValueOnce(mockTodos).mockResolvedValueOnce([
      updatedTodo,
      mockTodos[1]
    ]);
    vi.mocked(updateTodo).mockResolvedValue({
      ...updatedTodo
    });

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Plan feature")).toBeInTheDocument();

    await user.click(screen.getAllByRole("button", { name: "Edit" })[0]);

    const editInput = screen.getByLabelText("Edit Plan feature");
    await waitFor(() => {
      expect(editInput).toHaveFocus();
    });

    await user.clear(editInput);
    await user.type(editInput, "Plan release");
    await user.selectOptions(screen.getByLabelText("Edit priority for Plan feature"), "low");
    await user.clear(screen.getByLabelText("Edit due date for Plan feature"));
    await user.type(screen.getByLabelText("Edit due date for Plan feature"), "2026-04-12");
    await user.click(screen.getByRole("button", { name: "Save" }));

    await waitFor(() => {
      expect(updateTodo).toHaveBeenCalledWith(1, {
        title: "Plan release",
        priority: "low",
        due_date: "2026-04-12"
      });
    });

    expect(screen.getByText("Plan release")).toBeInTheDocument();
    expect(screen.getAllByText("Low").length).toBeGreaterThan(0);
    expect(screen.getByText("Overdue: 2026-04-12")).toBeInTheDocument();
  });

  it("cancels edit mode on Escape without saving", async () => {
    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Plan feature")).toBeInTheDocument();

    await user.click(screen.getAllByRole("button", { name: "Edit" })[0]);

    const editInput = screen.getByLabelText("Edit Plan feature");
    await user.clear(editInput);
    await user.type(editInput, "Discarded change");
    await user.keyboard("{Escape}");

    expect(updateTodo).not.toHaveBeenCalled();
    expect(screen.getByText("Plan feature")).toBeInTheDocument();
    expect(screen.queryByLabelText("Edit Plan feature")).not.toBeInTheDocument();
  });

  it("still allows a later blur-save after an Escape cancel", async () => {
    vi.mocked(fetchTodos)
      .mockResolvedValueOnce(mockTodos)
      .mockResolvedValueOnce([
        {
          ...mockTodos[0],
          title: "Saved after escape",
          priority: "high",
          due_date: "2026-04-11"
        },
        mockTodos[1]
      ]);
    vi.mocked(updateTodo).mockResolvedValueOnce({
      ...mockTodos[0],
      title: "Saved after escape",
      priority: "high",
      due_date: "2026-04-11"
    });

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Plan feature")).toBeInTheDocument();

    await user.click(screen.getAllByRole("button", { name: "Edit" })[0]);
    const firstEditInput = screen.getByLabelText("Edit Plan feature");
    await user.clear(firstEditInput);
    await user.type(firstEditInput, "Discarded change");
    await user.keyboard("{Escape}");

    await user.click(screen.getAllByRole("button", { name: "Edit" })[0]);
    const secondEditInput = screen.getByLabelText("Edit Plan feature");
    await user.clear(secondEditInput);
    await user.type(secondEditInput, "Saved after escape");
    await user.click(screen.getByRole("button", { name: "active" }));

    await waitFor(() => {
      expect(updateTodo).toHaveBeenCalledWith(1, {
        title: "Saved after escape",
        priority: "high",
        due_date: "2026-04-11"
      });
    });
  });

  it("shows recent history and only one undo control", async () => {
    vi.mocked(fetchHistory).mockResolvedValue(mockHistory);
    render(<App />);

    expect(await screen.findByText('Deleted "Write docs".')).toBeInTheDocument();
    expect(screen.getByText('Created "Write docs".')).toBeInTheDocument();
    expect(screen.getAllByRole("button", { name: "Undo latest action" })).toHaveLength(1);
  });

  it("renders overdue cues for overdue active todos", async () => {
    vi.mocked(fetchTodos).mockResolvedValue([
      {
        ...mockTodos[0],
        due_date: "2000-01-01"
      }
    ]);

    render(<App />);

    expect(await screen.findByText("Overdue: 2000-01-01")).toBeInTheDocument();
  });

  it("shows conflict feedback for stale undo failures", async () => {
    vi.mocked(fetchHistory).mockResolvedValue(mockHistory);
    vi.mocked(undoHistory).mockRejectedValue(
      new Error("Only the latest undoable action can be undone.")
    );

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText('Deleted "Write docs".')).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Undo latest action" }));

    expect(
      await screen.findByText("Only the latest undoable action can be undone.")
    ).toBeInTheDocument();
  });

  it("updates todo and history state after a successful undo", async () => {
    vi.mocked(fetchHistory).mockResolvedValue(mockHistory);
    vi.mocked(undoHistory).mockResolvedValue({
      todos: [mockTodos[0]],
      history: [
        {
          ...mockHistory[0],
          undone: true,
          undoable: false
        }
      ]
    });

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText('Deleted "Write docs".')).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "Undo latest action" }));

    await waitFor(() => {
      expect(undoHistory).toHaveBeenCalledWith(10);
    });

    expect(screen.getByText("Undone")).toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Undo latest action" })).not.toBeInTheDocument();
  });

  it("saves on blur for a valid edit and rejects an empty title", async () => {
    vi.mocked(fetchTodos)
      .mockResolvedValueOnce(mockTodos)
      .mockResolvedValueOnce([
        {
          ...mockTodos[0],
          title: "Blur saved"
        },
        mockTodos[1]
      ]);
    vi.mocked(updateTodo).mockResolvedValueOnce({
      ...mockTodos[0],
      title: "Blur saved"
    });

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Plan feature")).toBeInTheDocument();

    await user.click(screen.getAllByRole("button", { name: "Edit" })[0]);
    const validEditInput = screen.getByLabelText("Edit Plan feature");
    await user.clear(validEditInput);
    await user.type(validEditInput, "Blur saved");
    fireEvent.blur(validEditInput, { relatedTarget: screen.getByRole("button", { name: "active" }) });

    await waitFor(() => {
      expect(updateTodo).toHaveBeenCalledWith(1, {
        title: "Blur saved",
        priority: "high",
        due_date: "2026-04-11"
      });
    });

    expect(screen.getByText("Blur saved")).toBeInTheDocument();

    await user.click(screen.getAllByRole("button", { name: "Edit" })[0]);
    const invalidEditInput = screen.getByLabelText("Edit Blur saved");
    await user.clear(invalidEditInput);
    await user.type(invalidEditInput, "   ");
    fireEvent.blur(invalidEditInput, { relatedTarget: screen.getByRole("button", { name: "active" }) });

    expect(updateTodo).toHaveBeenCalledTimes(1);
    expect(await screen.findByText("Todo title cannot be empty.")).toBeInTheDocument();
    expect(screen.getByLabelText("Edit Blur saved")).toBeInTheDocument();
  });
});
