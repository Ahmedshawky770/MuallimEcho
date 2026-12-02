import { describe, expect, it } from "vitest";
import { strings, t, type Lang, type StringKey } from "./i18n";

const arKeys = Object.keys(strings.ar) as StringKey[];
const enKeys = Object.keys(strings.en) as StringKey[];

describe("i18n", () => {
  it("has identical key sets for ar and en", () => {
    expect([...arKeys].sort()).toEqual([...enKeys].sort());
  });

  it("returns the translated string", () => {
    expect(t("ar", "play")).toBe("تشغيل");
    expect(t("en", "play")).toBe("Play");
  });

  it("has no empty translations", () => {
    for (const lang of ["ar", "en"] as Lang[]) {
      for (const key of arKeys) {
        expect(strings[lang][key].length).toBeGreaterThan(0);
      }
    }
  });
});