import type { RefObject } from "react";
import { t, type Lang } from "../i18n";
import { BASMALA, stripBasmala, surahMatches } from "../lib/quran";
import type { AyahText, CurrentAyah, Reciter, Surah } from "../types";
import Button from "./Button";

type Props = {
  lang: Lang;
  surahs: Surah[];
  surah: number;
  onSelectSurah: (n: number) => void;
  surahSearch: string;
  onSearch: (q: string) => void;
  reciters: Reciter[];
  reciterId: string;
  onReciter: (id: string) => void;
  downloaded: number[];
  isPlaying: boolean;
  onToggleSurah: () => void;
  onRestartSurah: () => void;
  fontScale: number;
  onFontScale: (v: number) => void;
  ayahs: AyahText[];
  current: CurrentAyah | null;
  activeAyahRef: RefObject<HTMLDivElement | null>;
  onPlayAyah: (ayah: number) => void;
};

export default function MushafView(props: Props) {
  const {
    lang,
    surahs,
    surah,
    onSelectSurah,
    surahSearch,
    onSearch,
    reciters,
    reciterId,
    onReciter,
    downloaded,
    isPlaying,
    onToggleSurah,
    onRestartSurah,
    fontScale,
    onFontScale,
    ayahs,
    current,
    activeAyahRef,
    onPlayAyah,
  } = props;

  const visible = surahs.filter((s) => surahMatches(s, surahSearch));
  const isActive = (a: number) => current?.surah === surah && current?.ayah === a;

  return (
    <section className="mushaf">
      <div className="mushaf-toolbar">
        <input
          className="search"
          type="text"
          placeholder={t(lang, "search")}
          value={surahSearch}
          onChange={(e) => onSearch(e.target.value)}
        />
        <select value={reciterId} onChange={(e) => onReciter(e.target.value)}>
          {reciters.length === 0 && <option value="">{t(lang, "noReciters")}</option>}
          {reciters.map((r) => (
            <option key={r.id} value={r.id}>{r.name}</option>
          ))}
        </select>
        <select value={surah} onChange={(e) => onSelectSurah(Number(e.target.value))}>
          {visible.map((s) => (
            <option key={s.number} value={s.number}>
              {s.number}. {s.name_ar}{downloaded.includes(s.number) ? " ✓" : ""}
            </option>
          ))}
        </select>
        <div className="mushaf-tools">
          <Button icon variant="primary" ariaLabel={isPlaying ? t(lang, "stop") : t(lang, "play")} onClick={onToggleSurah}>
            {isPlaying ? "■" : "▶"}
          </Button>
          <Button icon variant="secondary" ariaLabel={t(lang, "restart")} onClick={onRestartSurah}>↻</Button>
          <Button icon variant="secondary" cooldownMs={120} onClick={() => onFontScale(Math.max(0.7, +(fontScale - 0.1).toFixed(2)))}>A−</Button>
          <Button icon variant="secondary" cooldownMs={120} onClick={() => onFontScale(Math.min(1.8, +(fontScale + 0.1).toFixed(2)))}>A+</Button>
        </div>
      </div>
      <div className="surah-strip" dir="rtl">
        {visible.map((s) => (
          <button
            key={s.number}
            type="button"
            className={s.number === surah ? "active" : ""}
            onClick={() => onSelectSurah(s.number)}
          >{s.name_ar.replace(/^سُورَةُ\s*/, "")}</button>
        ))}
      </div>
      {surah !== 1 && surah !== 9 && <div className="basmala">{BASMALA}</div>}
      <div className="ayahs">
        {ayahs.map((a) => (
          <div
            key={a.ayah}
            ref={isActive(a.ayah) ? activeAyahRef : undefined}
            className={`ayah ${isActive(a.ayah) ? "active" : ""}`}
          >
            <span className="ayah-num">{a.ayah}</span>
            <p className="ayah-text" style={{ fontSize: `${24 * fontScale}px` }}>
              {surah === 1 ? a.text : stripBasmala(a.text)}
            </p>
            <Button variant="ghost" className="ayah-play" pendingLabel={t(lang, "preparing")} onClick={() => onPlayAyah(a.ayah)}>{t(lang, "playAyah")}</Button>
          </div>
        ))}
      </div>
    </section>
  );
}