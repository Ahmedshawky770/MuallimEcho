import { describe, expect, it, vi } from "vitest";
import { fireEvent, render } from "@testing-library/react";
import { useKeyboardShortcuts, type ShortcutActions } from "./useKeyboardShortcuts";

function Harness({ actions }: { actions: ShortcutActions }) {
  useKeyboardShortcuts(actions);
  return null;
}

const actions = (): ShortcutActions => ({
  onToggle: vi.fn(),
  onNext: vi.fn(),
  onPrev: vi.fn(),
  onHelp: vi.fn(),
});

describe("useKeyboardShortcuts", () => {
  it("maps Space / arrows / ? to the callbacks", () => {
    const a = actions();
    render(<Harness actions={a} />);
    fireEvent.keyDown(window, { key: " " });
    fireEvent.keyDown(window, { key: "ArrowRight" });
    fireEvent.keyDown(window, { key: "ArrowLeft" });
    fireEvent.keyDown(window, { key: "?" });
    expect(a.onToggle).toHaveBeenCalledTimes(1);
    expect(a.onNext).toHaveBeenCalledTimes(1);
    expect(a.onPrev).toHaveBeenCalledTimes(1);
    expect(a.onHelp).toHaveBeenCalledTimes(1);
  });

  it("ignores keys while typing in an input", () => {
    const a = actions();
    const { container } = render(
      <>
        <input aria-label="field" />
        <Harness actions={a} />
      </>,
    );
    const input = container.querySelector("input") as HTMLInputElement;
    input.focus();
    fireEvent.keyDown(input, { key: " " });
    fireEvent.keyDown(input, { key: "ArrowRight" });
    expect(a.onToggle).not.toHaveBeenCalled();
    expect(a.onNext).not.toHaveBeenCalled();
  });

  it("detaches when disabled", () => {
    const a = actions();
    render(<Harness actions={{ ...a, enabled: false }} />);
    fireEvent.keyDown(window, { key: " " });
    expect(a.onToggle).not.toHaveBeenCalled();
  });
});