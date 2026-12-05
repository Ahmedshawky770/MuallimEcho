import { useEffect, useRef } from "react";

export type ToastKind = "ok" | "err" | "info";
export type ToastData = { id: number; msg: string; kind: ToastKind };

type Props = {
  toast: ToastData | null;
  onClose: () => void;
};

/** Transient status message. Auto-dismisses after a short delay. */
export default function Toast({ toast, onClose }: Props) {
  // Keep the latest onClose without re-arming the timer on every parent render
  // (the elapsed ticker re-renders App ~5×/s while playing).
  const onCloseRef = useRef(onClose);
  onCloseRef.current = onClose;

  useEffect(() => {
    if (!toast) return;
    const id = setTimeout(() => onCloseRef.current(), 2600);
    return () => clearTimeout(id);
  }, [toast]);

  if (!toast) return null;
  return (
    <div className={`toast toast-${toast.kind}`} role="status" aria-live="polite">
      <span className="toast-dot" aria-hidden="true" />
      <span>{toast.msg}</span>
    </div>
  );
}