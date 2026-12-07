import { t, type Lang } from "../i18n";
import { mmss } from "../lib/quran";
import type { CurrentAyah, Phase } from "../types";
import Button from "./Button";
import Waveform from "./Waveform";

type Props = {
  lang: Lang;
  phase: Phase;
  prep: { prepared: number; total: number } | null;
  current: CurrentAyah | null;
  elapsed: number;
  totalMs: number;
  isPlaying: boolean;
  paused: boolean;
  /** Normalized peak amplitudes for the current ayah (empty = no waveform). */
  waveform?: number[];
  /** Ayah range of the current sequence, for the markers strip. */
  range?: { from: number; to: number } | null;
  onPrev: () => void;
  onPlay: () => void;
  onPause: () => void;
  onResume: () => void;
  onNext: () => void;
};

export default function NowBar(props: Props) {
  const {
    lang, phase, prep, current, elapsed, totalMs, isPlaying, paused, waveform, range,
    onPrev, onPlay, onPause, onResume, onNext,
  } = props;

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
  const toggleLabel = isPlaying ? t(lang, "pause") : paused ? t(lang, "resume") : t(lang, "play");

  // Ayah markers: a compact strip of dots for the whole requested range.
  const markers: number[] = [];
  if (range && range.to >= range.from && range.to - range.from <= 300) {
    for (let a = range.from; a <= range.to; a++) markers.push(a);
  }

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
        {waveform && waveform.length > 0 ? (
          <Waveform values={waveform} progress={totalMs > 0 ? elapsed / totalMs : 0} />
        ) : (
          <div className="bar">
            <div className="fill" style={{ width: `${pct}%` }} />
          </div>
        )}
      </div>
      {markers.length > 0 && current && (
        <div className="ayah-markers" aria-hidden="true">
          {markers.map((a) => (
            <span
              key={a}
              className={`ayah-dot${a === current.ayah ? " active" : ""}${a < current.ayah ? " done" : ""}`}
            />
          ))}
        </div>
      )}
      <div className="transport">
        <Button icon variant="secondary" ariaLabel={t(lang, "prev")} cooldownMs={250} onClick={onPrev}>⏮</Button>
        <Button
          icon
          variant="primary"
          ariaLabel={toggleLabel}
          cooldownMs={250}
          onClick={isPlaying ? onPause : paused ? onResume : onPlay}
        >
          {isPlaying ? "⏸" : "▶"}
        </Button>
        <Button icon variant="secondary" ariaLabel={t(lang, "next")} cooldownMs={250} onClick={onNext}>⏭</Button>
      </div>
    </div>
  );
}