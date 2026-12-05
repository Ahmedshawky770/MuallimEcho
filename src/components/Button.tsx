import { useRef, useState, type ReactNode } from "react";

export type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";

type Props = {
  children: ReactNode;
  onClick?: () => void | Promise<void>;
  variant?: ButtonVariant;
  /** Render as a compact square icon button. */
  icon?: boolean;
  /** Label shown (with a spinner) while an async onClick is in flight. */
  pendingLabel?: string;
  /** Minimum milliseconds between two accepted clicks (rate limit). */
  cooldownMs?: number;
  disabled?: boolean;
  ariaLabel?: string;
  className?: string;
};

/**
 * Action button with built-in rate limiting and pending feedback.
 *
 * - Clicks inside `cooldownMs` of the previous accepted click are ignored, so a
 *   double-tap or a held key cannot fire the same action twice.
 * - When `onClick` returns a promise, the button shows a spinner and
 *   `pendingLabel` and is disabled until it settles.
 */
export default function Button({
  children,
  onClick,
  variant = "secondary",
  icon = false,
  pendingLabel,
  cooldownMs = 400,
  disabled = false,
  ariaLabel,
  className = "",
}: Props) {
  const [pending, setPending] = useState(false);
  const busy = useRef(false);
  const last = useRef(0);

  const handleClick = async () => {
    const now = Date.now();
    if (busy.current || disabled) return;
    if (now - last.current < cooldownMs) return;
    last.current = now;
    busy.current = true;
    setPending(true);
    try {
      const result = onClick?.();
      if (result && typeof (result as Promise<void>).then === "function") {
        await result;
      }
    } finally {
      busy.current = false;
      setPending(false);
    }
  };

  const classes = [
    "btn",
    `btn-${variant}`,
    icon ? "btn-icon" : "",
    pending ? "is-pending" : "",
    className,
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <button
      type="button"
      className={classes}
      aria-label={ariaLabel}
      aria-busy={pending}
      disabled={disabled || pending}
      onClick={handleClick}
    >
      {pending && <span className="spinner" aria-hidden="true" />}
      <span className="btn-label">{pending && pendingLabel ? pendingLabel : children}</span>
    </button>
  );
}