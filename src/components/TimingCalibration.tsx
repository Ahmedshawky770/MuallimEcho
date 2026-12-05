import { t, type Lang } from "../i18n";
import type { Timing } from "../types";
import NumberField from "../NumberField";
import Button from "./Button";

type Props = {
  lang: Lang;
  error: string;
  surah: number;
  onSurah: (v: number) => void;
  timing: Timing | null;
  onUpdate: (idx: number, field: "start_ms" | "end_ms", v: number) => void;
  onBack: () => void;
  onSave: () => void;
};

export default function TimingCalibration(props: Props) {
  const { lang, error, surah, onSurah, timing, onUpdate, onBack, onSave } = props;
  return (
    <div className="app">
      <header><h1>{t(lang, "timingCalib")}</h1></header>
      {error && <div className="error">{error}</div>}
      <section className="controls">
        <NumberField label={t(lang, "surah")} value={surah} min={1} max={114} onCommit={onSurah} />
        <Button variant="secondary" onClick={onBack}>{t(lang, "back")}</Button>
      </section>
      {timing ? (
        <section className="settings">
          {timing.ayahs.map((a, i) => (
            <div key={a.ayah} className="row">
              <span>{t(lang, "ayah")} {a.ayah}</span>
              <NumberField label={t(lang, "startMs")} value={a.start_ms} min={0} onCommit={(v) => onUpdate(i, "start_ms", v)} />
              <NumberField label={t(lang, "endMs")} value={a.end_ms} min={0} onCommit={(v) => onUpdate(i, "end_ms", v)} />
            </div>
          ))}
          <Button variant="primary" pendingLabel={t(lang, "saving")} onClick={onSave}>{t(lang, "save")}</Button>
        </section>
      ) : (
        <section className="settings">
          <div className="muted">{t(lang, "noTiming")}</div>
        </section>
      )}
    </div>
  );
}