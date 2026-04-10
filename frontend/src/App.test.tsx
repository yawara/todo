import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import App, { getVisibleTodos } from "./App";
import type { Todo } from "./types";

vi.mock("./api", () => ({
  fetchTodos: vi.fn(),
  createTodo: vi.fn(),
  updateTodo: vi.fn(),
  updateAllTodos: vi.fn(),
  clearCompletedTodos: vi.fn(),
  deleteTodo: vi.fn()
}));

import {
  clearCompletedTodos,
  createTodo,
  fetchTodos,
  updateAllTodos,
  updateTodo
} from "./api";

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

  it("shows the remaining active count and meaningful bulk controls", async () => {
    vi.mocked(fetchTodos)
      .mockResolvedValueOnce(mockTodos)
      .mockResolvedValueOnce([]);
    vi.mocked(updateAllTodos).mockResolvedValue([
      {
        ...mockTodos[0],
        completed: true
      },
      mockTodos[1]
    ]);
    vi.mocked(clearCompletedTodos).mockResolvedValue(undefined);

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

    await user.click(screen.getByRole("button", { name: "Clear completed" }));

    await waitFor(() => {
      expect(clearCompletedTodos).toHaveBeenCalled();
    });
    await waitFor(() => {
      expect(fetchTodos).toHaveBeenCalledTimes(2);
    });

    expect(await screen.findByText("Nothing here yet.")).toBeInTheDocument();
    expect(screen.queryByText("Plan feature")).not.toBeInTheDocument();
    expect(screen.queryByText("Ship feature")).not.toBeInTheDocument();
    expect(screen.queryByRole("button", { name: "Clear completed" })).not.toBeInTheDocument();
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
    await waitFor(() => {
      expect(fetchTodos).toHaveBeenCalledTimes(2);
    });

    expect(screen.getByText("Plan feature")).toBeInTheDocument();
    expect(screen.queryByText("Ship feature")).not.toBeInTheDocument();
    expect(
      await screen.findByText("Completed todos were cleared, but refreshing the list failed."),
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

  it("autofocuses edit mode and saves a valid title on Enter", async () => {
    vi.mocked(updateTodo).mockResolvedValue({
      ...mockTodos[0],
      title: "Plan release"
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
    await user.type(editInput, "Plan release{Enter}");

    await waitFor(() => {
      expect(updateTodo).toHaveBeenCalledWith(1, { title: "Plan release" });
    });

    expect(screen.getByText("Plan release")).toBeInTheDocument();
    expect(screen.queryByLabelText("Edit Plan feature")).not.toBeInTheDocument();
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
    vi.mocked(updateTodo).mockResolvedValueOnce({
      ...mockTodos[0],
      title: "Saved after escape"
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
      expect(updateTodo).toHaveBeenCalledWith(1, { title: "Saved after escape" });
    });

    expect(screen.getByText("Saved after escape")).toBeInTheDocument();
  });

  it("does not save when keyboard navigation moves focus to Cancel", async () => {
    const user = userEvent.setup();
    render(<App />);

    expect(await screen.findByText("Plan feature")).toBeInTheDocument();

    await user.click(screen.getAllByRole("button", { name: "Edit" })[0]);

    const editInput = screen.getByLabelText("Edit Plan feature");
    await user.clear(editInput);
    await user.type(editInput, "Discarded by cancel button");
    await user.tab();
    await user.tab();
    await user.keyboard("{Enter}");

    expect(updateTodo).not.toHaveBeenCalled();
    expect(screen.getByText("Plan feature")).toBeInTheDocument();
    expect(screen.queryByLabelText("Edit Plan feature")).not.toBeInTheDocument();
  });

  it("saves on blur for a valid edit and rejects an empty title", async () => {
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
    fireEvent.blur(validEditInput);

    await waitFor(() => {
      expect(updateTodo).toHaveBeenCalledWith(1, { title: "Blur saved" });
    });

    expect(screen.getByText("Blur saved")).toBeInTheDocument();

    await user.click(screen.getAllByRole("button", { name: "Edit" })[0]);
    const invalidEditInput = screen.getByLabelText("Edit Blur saved");
    await user.clear(invalidEditInput);
    await user.type(invalidEditInput, "   ");
    fireEvent.blur(invalidEditInput);

    expect(updateTodo).toHaveBeenCalledTimes(1);
    expect(await screen.findByText("Todo title cannot be empty.")).toBeInTheDocument();
    expect(screen.getByLabelText("Edit Blur saved")).toBeInTheDocument();
  });
});
