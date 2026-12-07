import { describe, expect, it } from "vitest";
import { render } from "@testing-library/react";
import Waveform from "./Waveform";

describe("Waveform", () => {
  it("renders one bar per value", () => {
    const { container } = render(<Waveform values={[0.1, 0.5, 1]} progress={0} />);
    expect(container.querySelectorAll(".wave-bar")).toHaveLength(3);
  });

  it("marks the played portion in accent", () => {
    const { container } = render(<Waveform values={[1, 1, 1, 1]} progress={0.5} />);
    expect(container.querySelectorAll(".wave-bar.played")).toHaveLength(2);
  });

  it("handles an empty waveform without crashing", () => {
    const { container } = render(<Waveform values={[]} progress={0} />);
    expect(container.querySelectorAll(".wave-bar")).toHaveLength(0);
  });
});