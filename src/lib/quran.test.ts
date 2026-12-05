import { describe, expect, it } from "vitest";
import { BASMALA, mmss, norm, stripBasmala, surahMatches } from "./quran";
import type { Surah } from "../types";

const baqara: Surah = { number: 2, name_ar: "سُورَةُ البَقَرَةِ", ayah_count: 286, revelation: "Madani" };

describe("norm", () => {
  it("strips diacritics and trims", () => {
    expect(norm("  بِسْمِ  ")).toBe("بسم");
  });
});

describe("surahMatches", () => {
  it("matches empty query", () => {
    expect(surahMatches(baqara, "   ")).toBe(true);
  });
  it("matches by number", () => {
    expect(surahMatches(baqara, "2")).toBe(true);
    expect(surahMatches(baqara, "3")).toBe(false);
  });
  it("matches by normalized name", () => {
    expect(surahMatches(baqara, "البقرة")).toBe(true);
  });
});

describe("stripBasmala", () => {
  it("removes a glued basmala prefix", () => {
    const glued = `${BASMALA}الٓمٓ`;
    expect(stripBasmala(glued)).toBe("الٓمٓ");
  });
  it("leaves text without a basmala unchanged", () => {
    expect(stripBasmala("يَٰٓأَيُّهَا")).toBe("يَٰٓأَيُّهَا");
  });
});

describe("mmss", () => {
  it("formats non-negative ms as MM:SS", () => {
    expect(mmss(0)).toBe("00:00");
    expect(mmss(65_000)).toBe("01:05");
    expect(mmss(-5)).toBe("00:00");
  });
});