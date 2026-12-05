import { t, type Lang } from "../i18n";
import { surahMatches } from "../lib/quran";
import type { Surah } from "../types";
import NumberField from "../NumberField";
import Button from "./Button";

type Props = {
  lang: Lang;
  surahSearch: string;
  onSearch: (q: string) => void;
  surah: number;
  onSelectSurah: (n: number) => void;
  surahs: Surah[];
  downloaded: number[];
  from: number;
  onFrom: (v: number) => void;
  to: number;
  onTo: (v: number) => void;
  selectedSurah?: Surah;
  onPlay: () => void;
  onRestartAyah: () => void;
  onCalibrate: () => void;
  onTimingCalib: () => void;
  onToggleLang: () => void;
};

export default function ControlsPanel(props: Props) {
  const {
    lang, surahSearch, onSearch, surah, onSelectSurah, surahs, downloaded,
    from, onFrom, to, onTo, selectedSurah,
    onPlay, onRestartAyah, onCalibrate, onTimingCalib, onToggleLang,
  } = props;
  const maxAyah = selectedSurah?.ayah_count ?? 1;
  return (
    <section className="controls">
      <input
        className="search"
        type="text"
        placeholder={t(lang, "search")}
        value={surahSearch}
        onChange={(e) => onSearch(e.target.value)}
      />
      <label>
        {t(lang, "surah")}
        <select value={surah} onChange={(e) => onSelectSurah(Number(e.target.value))}>
          {surahs.filter((s) => surahMatches(s, surahSearch)).map((s) => (
            <option key={s.number} value={s.number}>
              {s.number}. {s.name_ar}{downloaded.includes(s.number) ? " ✓" : ""}
            </option>
          ))}
        </select>
      </label>
      <NumberField label={t(lang, "from")} value={from} min={1} max={maxAyah} onCommit={onFrom} />
      <NumberField label={t(lang, "to")} value={to} min={1} max={maxAyah} onCommit={onTo} />
      <Button variant="primary" pendingLabel={t(lang, "preparing")} onClick={onPlay}>{t(lang, "play")}</Button>
      <Button variant="secondary" pendingLabel={t(lang, "preparing")} onClick={onRestartAyah}>{t(lang, "restart")}</Button>
      <Button variant="secondary" onClick={onCalibrate}>{t(lang, "calibrate")}</Button>
      <Button variant="secondary" onClick={onTimingCalib}>{t(lang, "timingCalib")}</Button>
      <Button variant="ghost" onClick={onToggleLang}>{lang === "ar" ? "EN" : "AR"}</Button>
    </section>
  );
}