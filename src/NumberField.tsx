import { useEffect, useState } from "react";
import { clamp, parseNumberDraft } from "./format";

type Props = {
  label: string;
  value: number;
  min?: number;
  max?: number;
  step?: number;
  onCommit: (value: number) => void;
};

/**
 * Numeric input that keeps a local draft and only commits on blur / Enter.
 * This avoids writing to disk on every keystroke and never emits `NaN`
 * (empty / invalid input falls back to the current value).
 */
export default function NumberField({ label, value, min, max, step, onCommit }: Props) {
  const [draft, setDraft] = useState(String(value));

  useEffect(() => {
    setDraft(String(value));
  }, [value]);

  const commit = () => {
    const parsed = parseNumberDraft(draft, value);
    const next = clamp(parsed, min ?? Number.NEGATIVE_INFINITY, max ?? Number.POSITIVE_INFINITY);
    setDraft(String(next));
    if (next !== value) onCommit(next);
  };

  return (
    <label>
      {label}
      <input
        type="number"
        value={draft}
        min={min}
        max={max}
        step={step}
        onChange={(e) => setDraft(e.target.value)}
        onBlur={commit}
        onKeyDown={(e) => {
          if (e.key === "Enter") e.currentTarget.blur();
        }}
      />
    </label>
  );
}