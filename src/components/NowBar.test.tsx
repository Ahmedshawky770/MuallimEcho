import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import NowBar from "./NowBar";

const base = {
  lang: "ar" as const,
  prep: null,
  current: null,
  elapsed: 0,
  totalMs: 0,
  isPlaying: false,
  paused: false,
  onPrev: () => {},
  onPlay: () => {},
  onPause: () => {},
  onResume: () => {},
  onNext: () => {},
};

describe("NowBar", () => {
  it("renders the listen phase and current ayah", () => {
    render(
      <NowBar
        {...base}
        phase="listen"
        current={{ surah: 2, ayah: 5 }}
        elapsed={5_000}
        totalMs={10_000}
      />,
    );
    expect(screen.getByText("استمع")).toBeInTheDocument();
    expect(screen.getByText(/سورة 2 آية 5/)).toBeInTheDocument();
    expect(screen.getByText("00:05 / 00:10")).toBeInTheDocument();
  });

  it("shows the preparing counter", () => {
    render(
      <NowBar
        {...base}
        lang="en"
        phase="preparing"
        prep={{ prepared: 3, total: 10 }}
      />,
    );
    expect(screen.getByText(/Preparing.*3\/10/)).toBeInTheDocument();
  });

  it("renders nothing for the idle phase label", () => {
    render(<NowBar {...base} phase="idle" />);
    expect(screen.queryByText("استمع")).not.toBeInTheDocument();
  });

  it("wires the transport buttons", () => {
    const onPlay = vi.fn();
    const onPause = vi.fn();
    const onNext = vi.fn();
    render(<NowBar {...base} phase="listen" isPlaying onPlay={onPlay} onPause={onPause} onNext={onNext} />);
    fireEvent.click(screen.getByLabelText("إيقاف مؤقت"));
    expect(onPause).toHaveBeenCalled();
    fireEvent.click(screen.getByLabelText("التالي"));
    expect(onNext).toHaveBeenCalled();
    expect(screen.queryByLabelText("إيقاف")).not.toBeInTheDocument();
  });

  it("renders the waveform and ayah markers when provided", () => {
    const { container } = render(
      <NowBar
        {...base}
        phase="listen"
        current={{ surah: 2, ayah: 3 }}
        elapsed={0}
        totalMs={10_000}
        waveform={[0.2, 0.8, 1]}
        range={{ from: 1, to: 5 }}
      />,
    );
    expect(container.querySelectorAll(".wave-bar")).toHaveLength(3);
    expect(container.querySelectorAll(".ayah-dot")).toHaveLength(5);
    // The linear bar is replaced by the waveform.
    expect(container.querySelector(".bar")).toBeNull();
  });
});