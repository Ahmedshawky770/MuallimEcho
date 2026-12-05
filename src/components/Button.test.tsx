import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import Button from "./Button";

describe("Button", () => {
  it("rate-limits rapid clicks within the cooldown window", () => {
    const onClick = vi.fn();
    render(<Button cooldownMs={400} onClick={onClick}>Go</Button>);
    const btn = screen.getByRole("button", { name: "Go" });
    fireEvent.click(btn);
    fireEvent.click(btn);
    fireEvent.click(btn);
    expect(onClick).toHaveBeenCalledTimes(1);
  });

  it("allows a click once the cooldown has elapsed", async () => {
    const onClick = vi.fn();
    render(<Button cooldownMs={0} onClick={onClick}>Go</Button>);
    const btn = screen.getByRole("button", { name: "Go" });
    fireEvent.click(btn);
    fireEvent.click(btn);
    expect(onClick).toHaveBeenCalledTimes(2);
    await waitFor(() => expect(btn).not.toBeDisabled());
  });

  it("shows the pending label and disables while an async action is in flight", async () => {
    let resolve: () => void = () => {};
    const pending = new Promise<void>((r) => {
      resolve = r;
    });
    render(
      <Button variant="primary" pendingLabel="Saving…" onClick={() => pending}>
        Save
      </Button>,
    );
    const btn = screen.getByRole("button", { name: "Save" });
    fireEvent.click(btn);
    expect(await screen.findByText("Saving…")).toBeInTheDocument();
    expect(btn).toBeDisabled();
    resolve();
    await waitFor(() => expect(btn).not.toBeDisabled());
  });

  it("does not fire when disabled", () => {
    const onClick = vi.fn();
    render(<Button disabled onClick={onClick}>Go</Button>);
    fireEvent.click(screen.getByRole("button", { name: "Go" }));
    expect(onClick).not.toHaveBeenCalled();
  });
});