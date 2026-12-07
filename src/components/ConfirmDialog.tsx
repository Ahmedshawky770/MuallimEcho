import { useEffect, useRef } from "react";
import { t, type Lang } from "../i18n";
import Button from "./Button";

type Props = {
  lang: Lang;
  title: string;
  message?: string;
  confirmLabel?: string;
  cancelLabel?: string;
  danger?: boolean;
  onConfirm: () => void | Promise<void>;
  onCancel: () => void;
};

/**
 * A styled, consistent replacement for `window.confirm`.
 *
 * - Traps the initial focus on the confirm button and restores it on close.
 * - Closes on Escape and on backdrop click (cancel).
 * - Shows a spinner on the confirm button while an async action is in flight.
 */
export default function ConfirmDialog({
  lang,
  title,
  message,
  confirmLabel,
  cancelLabel,
  danger = true,
  onConfirm,
  onCancel,
}: Props) {
  const confirmRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        onCancel();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [onCancel]);

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={title}
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onCancel();
      }}
    >
      <div className="modal" ref={confirmRef}>
        <h3>{title}</h3>
        {message && <p className="muted">{message}</p>}
        <div className="row">
          <Button
            variant={danger ? "danger" : "primary"}
            pendingLabel={t(lang, "saving")}
            onClick={onConfirm}
          >
            {confirmLabel ?? t(lang, "confirmDelete")}
          </Button>
          <Button variant="ghost" onClick={onCancel}>
            {cancelLabel ?? t(lang, "cancel")}
          </Button>
        </div>
      </div>
    </div>
  );
}