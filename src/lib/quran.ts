import type { Surah } from "../types";

export const BASMALA = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ";

/** Strip Quranic diacritics/tatweel and trim, for fuzzy text matching. */
export const norm = (s: string): string =>
  s.replace(/[\u0610-\u061A\u064B-\u065F\u0670\u06D6-\u06ED\u0640]/g, "").trim();

const DIAC = /[\u0610-\u061A\u064B-\u065F\u0670\u06D6-\u06ED\u0640]/;

/** A surah matches a query when the query is empty, its normalized name
 * contains the normalized query, or the query equals its number. */
export const surahMatches = (s: Surah, q: string): boolean =>
  !q.trim() || norm(s.name_ar).includes(norm(q)) || String(s.number) === q.trim();

/** Remove a leading basmala glued to the first ayah's stored text, keeping the
 * base letters (skipping diacritics) so the count aligns with `norm(BASMALA)`. */
export const stripBasmala = (text: string): string => {
  const b = norm(BASMALA);
  if (!norm(text).startsWith(b)) return text;
  let base = 0;
  let i = 0;
  for (; i < text.length; i++) {
    if (!DIAC.test(text[i])) base++;
    if (base === b.length) {
      i++;
      break;
    }
  }
  while (i < text.length && DIAC.test(text[i])) i++;
  return text.slice(i).trim();
};

/** Format milliseconds as `MM:SS` (never negative). */
export const mmss = (ms: number): string => {
  const s = Math.max(0, Math.floor(ms / 1000));
  return `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
};