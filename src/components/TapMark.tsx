import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { t, type Lang } from "../i18n";
import { mmss } from "../lib/quran";
import type { WholeTick } from "../types";
import Button from "./Button";
import NumberField from "../NumberField";

type Props = {
  lang: Lang;
  reciterId: string;
  surah: number;
  ayahCount: number;
  onSaved: () => void;
  onBack: () => void;
};

export default function TapMark({ lang, reciterId, surah, ayahCount, onSaved, onBack }: Props) {
  const [currentMs, setCurrentMs] = useState(0);
  const [totalMs, setTotalMs] = useState(0);
  const [marks, setMarks] = useState<number[]>([]);
  const [compensation, setCompensation] = useState(200);
  const [playing, setPlaying] = useState(true);
  const [saving, setSaving] = useState(false);
  const marksRef = useRef<number[]>([]);
  const compRef = useRef(compensation);
  const currentRef = useRef(currentMs);
  marksRef.current = marks;
  compRef.current = compensation;
  currentRef.current = currentMs;

  useEffect(() => {
    invoke("play_whole", { reciterId, surah }).catch(() => setPlaying(false));
    let cancelled = false;
    const unsubs: Array<() => void> = [];
    const track = (p: Promise<() => void>) => {
      p.then((u) => (cancelled ? u() : unsubs.push(u))).catch(() => {});
    };
    track(listen<WholeTick>("whole_tick", (e) => {
      setCurrentMs(e.payload.ms);
      setTotalMs(e.payload.total_ms);
    }));
    track(listen("whole_finished", () => setPlaying(false)));
    return () => {
      cancelled = true;
      unsubs.forEach((u) => {
        u();
      });
      invoke("stop").catch(() => {});
    };
  }, [reciterId, surah]);

  const mark = useCallback(async () => {
    if (marksRef.current.length >= ayahCount) return;
    const target = Math.max(0, currentRef.current - compRef.current);
    try {
      const snapped = await invoke<number>("snap_mark", { reciterId, surah, targetMs: target, windowMs: 250 });
      setMarks((prev) => (prev.length >= ayahCount ? prev : [...prev, snapped]));
    } catch {
      setMarks((prev) => (prev.length >= ayahCount ? prev : [...prev, target]));
    }
  }, [reciterId, surah, ayahCount]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.code === "Space") {
        e.preventDefault();
        void mark();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [mark]);

  const finish = async () => {
    setSaving(true);
    try {
      await invoke("save_tap_timing", { reciterId, surah, marksMs: marks });
      onSaved();
    } finally {
      setSaving(false);
    }
  };

  const pct = totalMs > 0 ? Math.min(100, (currentMs / totalMs) * 100) : 0;
  const done = marks.length >= ayahCount;

  return (
    <div className="app">
      <header><h1>{t(lang, "tapMark")}</h1></header>
      <main className="content">
        <section className="settings">
          <div className="muted">{t(lang, "tapHint")}</div>
          <div className="timeline" dir="ltr">
            <span className="time">{mmss(currentMs)} / {mmss(totalMs)}</span>
            <div className="bar"><div className="fill" style={{ width: `${pct}%` }} /></div>
          </div>
          <div>
            {t(lang, "nextAyahLabel")}: {Math.min(marks.length + 1, ayahCount)} / {ayahCount}
          </div>
          <div className="row">
            <Button variant="primary" pendingLabel={t(lang, "saving")} disabled={done} onClick={() => void mark()}>{t(lang, "markAyah")}</Button>
            <Button variant="secondary" onClick={() => { invoke("pause").catch(() => {}); }}>{t(lang, "pause")}</Button>
            <Button variant="secondary" onClick={() => { invoke("resume").catch(() => {}); setPlaying(true); }}>{t(lang, "resume")}</Button>
            <Button variant="secondary" onClick={() => { invoke("seek_whole", { ms: Math.max(0, currentMs - 5000) }).catch(() => {}); }}>{t(lang, "back5")}</Button>
            <Button variant="secondary" disabled={marks.length === 0} onClick={() => setMarks((p) => p.slice(0, -1))}>{t(lang, "undoMark")}</Button>
          </div>
          <NumberField label={t(lang, "compensation")} value={compensation} min={0} max={1000} step={50} onCommit={setCompensation} />
          <div className="row">
            <Button variant="primary" pendingLabel={t(lang, "saving")} disabled={!done || saving} onClick={() => void finish()}>{t(lang, "finishMark")}</Button>
            <Button variant="secondary" onClick={onBack}>{t(lang, "back")}</Button>
          </div>
          <div className="muted">{marks.length} / {ayahCount} · {playing ? t(lang, "play") : t(lang, "pause")}</div>
        </section>
      </main>
    </div>
  );
}