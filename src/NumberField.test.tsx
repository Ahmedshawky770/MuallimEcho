import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import NumberField from "./NumberField";

describe("NumberField", () => {
  it("renders the label and current value", () => {
    render(<NumberField label="Volume" value={1} onCommit={() => {}} />);
    expect(screen.getByLabelText("Volume")).toHaveValue(1);
  });

  it("commits a parsed value on blur", () => {
    const onCommit = vi.fn();
    render(<NumberField label="From" value={1} min={1} max={7} onCommit={onCommit} />);
    const input = screen.getByLabelText("From");
    fireEvent.change(input, { target: { value: "3" } });
    fireEvent.blur(input);
    expect(onCommit).toHaveBeenCalledWith(3);
  });

  it("clamps to the max on commit", () => {
    const onCommit = vi.fn();
    render(<NumberField label="To" value={1} min={1} max={7} onCommit={onCommit} />);
    const input = screen.getByLabelText("To");
    fireEvent.change(input, { target: { value: "99" } });
    fireEvent.blur(input);
    expect(onCommit).toHaveBeenCalledWith(7);
  });

  it("falls back to the current value on empty input", () => {
    const onCommit = vi.fn();
    render(<NumberField label="Gap" value={2} onCommit={onCommit} />);
    const input = screen.getByLabelText("Gap");
    fireEvent.change(input, { target: { value: "" } });
    fireEvent.blur(input);
    expect(onCommit).not.toHaveBeenCalled();
  });
});