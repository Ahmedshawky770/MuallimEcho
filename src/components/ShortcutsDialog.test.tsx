import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import ShortcutsDialog from "./ShortcutsDialog";

describe("ShortcutsDialog", () => {
  it("lists the shortcuts and closes", () => {
    const onClose = vi.fn();
    render(<ShortcutsDialog lang="en" onClose={onClose} />);
    expect(screen.getByText("Keyboard shortcuts")).toBeInTheDocument();
    expect(screen.getByText("Play / pause")).toBeInTheDocument();
    fireEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onClose).toHaveBeenCalled();
  });
});