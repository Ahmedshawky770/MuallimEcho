export function clamp(n: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, n));
}

/**
 * Parse a numeric input draft into a finite number.
 * Empty or invalid input yields `fallback` (never `NaN`/`0`).
 */
export function parseNumberDraft(draft: string, fallback: number): number {
  if (draft.trim() === "") return fallback;
  const v = Number(draft);
  return Number.isFinite(v) ? v : fallback;
}

/** Human-readable byte size (e.g. 1.5 MB). */
export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const i = Math.min(units.length - 1, Math.floor(Math.log(bytes) / Math.log(1024)));
  const value = bytes / 1024 ** i;
  return `${value.toFixed(i === 0 ? 0 : 1)} ${units[i]}`;
}