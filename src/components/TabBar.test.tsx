import { describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen } from "@testing-library/react";
import TabBar from "./TabBar";

describe("TabBar", () => {
  it("marks the active tab", () => {
    render(<TabBar lang="ar" tab="home" onChange={() => {}} />);
    expect(screen.getByText("الرئيسية").className).toContain("active");
    expect(screen.getByText("المصحف").className).not.toContain("active");
  });

  it("fires onChange with the clicked tab", () => {
    const onChange = vi.fn();
    render(<TabBar lang="ar" tab="home" onChange={onChange} />);
    fireEvent.click(screen.getByText("المصحف"));
    expect(onChange).toHaveBeenCalledWith("mushaf");
  });
});