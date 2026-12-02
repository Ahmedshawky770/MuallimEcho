import { describe, expect, it } from "vitest";
import { clamp, formatBytes, parseNumberDraft } from "./format";

describe("clamp", () => {
  it("bounds values", () => {
    expect(clamp(5, 0, 3)).toBe(3);
    expect(clamp(-1, 0, 3)).toBe(0);
    expect(clamp(2, 0, 3)).toBe(2);
  });
});

describe("parseNumberDraft", () => {
  it("falls back on empty or invalid input", () => {
    expect(parseNumberDraft("", 2)).toBe(2);
    expect(parseNumberDraft("   ", 2)).toBe(2);
    expect(parseNumberDraft("abc", 2)).toBe(2);
  });

  it("parses finite numbers", () => {
    expect(parseNumberDraft("3.5", 2)).toBe(3.5);
    expect(parseNumberDraft("-1", 2)).toBe(-1);
  });
});

describe("formatBytes", () => {
  it("formats sizes", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1024)).toBe("1.0 KB");
    expect(formatBytes(1.5 * 1024 * 1024)).toBe("1.5 MB");
  });
});