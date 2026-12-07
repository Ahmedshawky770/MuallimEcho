import { t, type Lang } from "../i18n";
import Button from "./Button";

type Props = {
  lang: Lang;
  onClose: () => void;
};

/** A small overlay listing the global keyboard shortcuts. */
export default function ShortcutsDialog({ lang, onClose }: Props) {
  const rows: Array<[string, string]> = [
    ["Space", t(lang, "shortcutPlay")],
    ["→", t(lang, "shortcutNext")],
    ["←", t(lang, "shortcutPrev")],
    ["?", t(lang, "shortcutHelp")],
  ];
  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-label={t(lang, "shortcuts")}
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="modal">
        <h3>{t(lang, "shortcuts")}</h3>
        <ul className="shortcuts">
          {rows.map(([key, label]) => (
            <li key={key}>
              <kbd>{key}</kbd>
              <span>{label}</span>
            </li>
          ))}
        </ul>
        <div className="row">
          <Button variant="primary" onClick={onClose}>{t(lang, "close")}</Button>
        </div>
      </div>
    </div>
  );
}