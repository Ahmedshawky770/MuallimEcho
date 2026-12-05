import { t, type Lang } from "../i18n";
import { surahMatches } from "../lib/quran";
import type { Surah } from "../types";
import NumberField from "../NumberField";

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
  onPause: () => void;
  onResume: () => void;
  onStop: () => void;
  onPrev: () => void;
  onNext: () => void;
  onRestartAyah: () => void;
  onCalibrate: () => void;
  onTimingCalib: () => void;
  onToggleLang: () => void;
};

export default function ControlsPanel(props: Props) {
  const {
    lang, surahSearch, onSearch, surah, onSelectSurah, surahs, downloaded,
    from, onFrom, to, onTo, selectedSurah,
    onPlay, onPause, onResume, onStop, onPrev, onNext, onRestartAyah,
    onCalibrate, onTimingCalib, onToggleLang,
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
      <button onClick={onPlay}>{t(lang, "play")}</button>
      <button onClick={onPause}>{t(lang, "pause")}</button>
      <button onClick={onResume}>{t(lang, "resume")}</button>
      <button onClick={onStop}>{t(lang, "stop")}</button>
      <button onClick={onPrev}>{t(lang, "prev")}</button>
      <button onClick={onNext}>{t(lang, "next")}</button>
      <button onClick={onRestartAyah}>{t(lang, "restart")}</button>
      <button onClick={onCalibrate}>{t(lang, "calibrate")}</button>
      <button onClick={onTimingCalib}>{t(lang, "timingCalib")}</button>
      <button onClick={onToggleLang}>{lang === "ar" ? "EN" : "AR"}</button>
    </section>
  );
}