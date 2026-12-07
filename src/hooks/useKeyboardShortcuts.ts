import { useEffect, useRef } from "react";

export type ShortcutActions = {
  /** Space: toggle play/pause. */
  onToggle: () => void;
  /** ArrowRight: next ayah. */
  onNext: () => void;
  /** ArrowLeft: previous ayah. */
  onPrev: () => void;
  /** "?" or "h": toggle the shortcuts hint. */
  onHelp: () => void;
  /** When false the listener is detached (e.g. a modal is open). */
  enabled?: boolean;
};

/** True when the event target is a text-entry control (so shortcuts don't fire). */
function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false;
  const tag = target.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return true;
  return target.isContentEditable;
}

/**
 * Global keyboard shortcuts for transport control.
 *
 * - Space → toggle play/pause
 * - ArrowRight → next ayah, ArrowLeft → previous ayah
 * - `?` (Shift+/ ) or `h` → toggle the shortcuts overlay
 *
 * Shortcuts are ignored while typing in a field, and the listener is detached
 * whenever `enabled` is false (so an open dialog owns the keyboard). The latest
 * callbacks are read through a ref so the listener is installed exactly once.
 */
export function useKeyboardShortcuts(actions: ShortcutActions) {
  const ref = useRef(actions);
  ref.current = actions;
  const enabled = actions.enabled ?? true;

  useEffect(() => {
    if (!enabled) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || isTypingTarget(e.target)) return;
      // Let the browser keep its own shortcuts (Ctrl/Cmd/Alt combos).
      if (e.ctrlKey || e.metaKey || e.altKey) return;
      switch (e.key) {
        case " ":
          e.preventDefault();
          ref.current.onToggle();
          break;
        case "ArrowRight":
          e.preventDefault();
          ref.current.onNext();
          break;
        case "ArrowLeft":
          e.preventDefault();
          ref.current.onPrev();
          break;
        case "?":
        case "h":
        case "H":
          e.preventDefault();
          ref.current.onHelp();
          break;
        default:
          break;
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [enabled]);
}