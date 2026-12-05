import { t, type Lang } from "../i18n";
import type { TrimResult } from "../types";
import NumberField from "../NumberField";

type Props = {
  lang: Lang;
  error: string;
  surah: number;
  ayah: number;
  onSurah: (v: number) => void;
  onAyah: (v: number) => void;
  startMs: number;
  endMs: number;
  onStartMs: (v: number) => void;
  onEndMs: (v: number) => void;
  trim: TrimResult | null;
  onBack: () => void;
  onSave: () => void;
};

export default function TrimCalibration(props: Props) {
  const { lang, error, surah, ayah, onSurah, onAyah, startMs, endMs, onStartMs, onEndMs, trim, onBack, onSave } =
    props;
  return (
    <div className="app">
      <header><h1>{t(lang, "calibTitle")}</h1></header>
      {error && <div className="error">{error}</div>}
      <section className="controls">
        <NumberField label={t(lang, "surah")} value={surah} min={1} max={114} onCommit={onSurah} />
        <NumberField label={t(lang, "ayah")} value={ayah} min={1} onCommit={onAyah} />
        <button onClick={onBack}>{t(lang, "back")}</button>
      </section>
      <section className="settings">
        <NumberField label={t(lang, "startMs")} value={startMs} min={0} onCommit={onStartMs} />
        <NumberField label={t(lang, "endMs")} value={endMs} min={0} onCommit={onEndMs} />
        {trim && <div>{t(lang, "duration")}: {trim.duration_ms}</div>}
        <button onClick={onSave}>{t(lang, "save")}</button>
      </section>
    </div>
  );
}