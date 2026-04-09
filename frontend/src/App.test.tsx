import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App, { getVisibleTodos } from "./App";
import type { Todo } from "./types";

vi.mock("./api", () => ({
  fetchTodos: vi.fn(),
  createTodo: vi.fn(),
  updateTodo: vi.fn(),
  deleteTodo: vi.fn()
}));

import { createTodo, fetchTodos, updateTodo } from "./api";

const mockTodos: Todo[] = [
  {
    id: 1,
    title: "Plan feature",
    completed: false,
    created_at: "2026-04-09 00:00:00",
    updated_at: "2026-04-09 00:00:00"
  },
  {
    id: 2,
    title: "Ship feature",
    completed: true,
    created_at: "2026-04-09 00:00:00",
    updated_at: "2026-04-09 00:00:00"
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
  });

  afterEach(() => {
    vi.clearAllMocks();
  });

  it("renders an empty state when there are no todos", async () => {
    vi.mocked(fetchTodos).mockResolvedValueOnce([]);
    render(<App />);

    expect(await screen.findByText("Nothing here yet.")).toBeInTheDocument();
  });

  it("creates a todo and filters visible items", async () => {
    vi.mocked(createTodo).mockResolvedValue({
      id: 3,
      title: "Review PR",
      completed: false,
      created_at: "2026-04-09 00:00:00",
      updated_at: "2026-04-09 00:00:00"
    });
    vi.mocked(updateTodo).mockResolvedValue({
      ...mockTodos[0],
      completed: true
    });

    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Plan feature")).toBeInTheDocument();

    await user.type(screen.getByLabelText("New task"), "Review PR");
    await user.click(screen.getByRole("button", { name: "Add todo" }));

    expect(await screen.findByText("Review PR")).toBeInTheDocument();

    const firstToggle = screen.getAllByRole("checkbox")[0];
    await user.click(firstToggle);

    await waitFor(() => {
      expect(updateTodo).toHaveBeenCalled();
    });

    await user.click(screen.getByRole("button", { name: "completed" }));

    expect(screen.getByText("Plan feature")).toBeInTheDocument();
    expect(screen.queryByText("Review PR")).not.toBeInTheDocument();
  });
});
