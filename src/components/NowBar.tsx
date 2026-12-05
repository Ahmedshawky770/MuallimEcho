import { t, type Lang } from "../i18n";
import { mmss } from "../lib/quran";
import type { CurrentAyah, Phase } from "../types";

type Props = {
  lang: Lang;
  phase: Phase;
  prep: { prepared: number; total: number } | null;
  current: CurrentAyah | null;
  elapsed: number;
  totalMs: number;
};

export default function NowBar({ lang, phase, prep, current, elapsed, totalMs }: Props) {
  const phaseLabel =
    phase === "idle"
      ? ""
      : phase === "listen"
        ? t(lang, "listen")
        : phase === "repeat"
          ? t(lang, "repeat")
          : phase === "preparing"
            ? `${t(lang, "preparing")}${prep && prep.total > 0 ? ` (${prep.prepared}/${prep.total})` : ""}`
            : phase === "finished"
              ? t(lang, "finished")
              : phase;

  const pct = totalMs > 0 ? Math.min(100, (elapsed / totalMs) * 100) : 0;

  return (
    <div className="nowbar">
      <span className="phase-label">{phaseLabel}</span>
      {current && (
        <span className="current">
          {t(lang, "surah")} {current.surah} {t(lang, "ayah")} {current.ayah}
        </span>
      )}
      <div className="timeline" dir="ltr">
        <span className="time">
          {mmss(elapsed)} / {mmss(totalMs)}
        </span>
        <div className="bar">
          <div className="fill" style={{ width: `${pct}%` }} />
        </div>
      </div>
    </div>
  );
}