import { t, type Lang } from "../i18n";
import Button from "./Button";

type Props = {
  lang: Lang;
  surah: number;
  onMark: () => void;
  onForce: () => void;
  onCancel: () => void;
};

export default function BlockedDialog({ lang, surah, onMark, onForce, onCancel }: Props) {
  return (
    <div className="modal-backdrop" role="dialog" aria-modal="true" aria-label={t(lang, "blockedTitle")}>
      <div className="modal">
        <h3>{t(lang, "blockedTitle")}</h3>
        <p className="muted">{t(lang, "blockedMsg")} (surah {surah})</p>
        <div className="row">
          <Button variant="primary" onClick={onMark}>{t(lang, "tapMark")}</Button>
          <Button variant="secondary" onClick={onForce}>{t(lang, "playWithWarning")}</Button>
          <Button variant="ghost" onClick={onCancel}>{t(lang, "cancel")}</Button>
        </div>
      </div>
    </div>
  );
}