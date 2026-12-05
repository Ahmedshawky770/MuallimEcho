import { describe, expect, it } from "vitest";
import { render, screen } from "@testing-library/react";
import NowBar from "./NowBar";

describe("NowBar", () => {
  it("renders the listen phase and current ayah", () => {
    render(
      <NowBar
        lang="ar"
        phase="listen"
        prep={null}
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
        lang="en"
        phase="preparing"
        prep={{ prepared: 3, total: 10 }}
        current={null}
        elapsed={0}
        totalMs={0}
      />,
    );
    expect(screen.getByText(/Preparing.*3\/10/)).toBeInTheDocument();
  });

  it("renders nothing for the idle phase label", () => {
    render(
      <NowBar lang="ar" phase="idle" prep={null} current={null} elapsed={0} totalMs={0} />,
    );
    expect(screen.queryByText("استمع")).not.toBeInTheDocument();
  });
});