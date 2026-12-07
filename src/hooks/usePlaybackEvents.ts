import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { t, type Lang } from "../i18n";
import type {
  AyahEvent,
  BlockedEvent,
  CurrentAyah,
  DownloadProgress,
  ImportDone,
  LibraryDone,
  Phase,
  PreparingEvent,
} from "../types";

export type PlaybackEvents = {
  phase: Phase;
  elapsed: number;
  totalMs: number;
  prep: { prepared: number; total: number } | null;
  current: CurrentAyah | null;
  text: string;
  /** Enter the "preparing" phase immediately (before the first backend event). */
  markPreparing: () => void;
  /** Clear the transport back to idle (used by Stop). */
  reset: () => void;
};

export type PlaybackEventOptions = {
  showText: boolean;
  lang: Lang;
  setError: (msg: string) => void;
  setDownloadStatus: (msg: string) => void;
  onDownloadDone: (surah: number) => void;
  onImportDone: (result: ImportDone) => void;
  onBlocked: (result: BlockedEvent) => void;
  onLibraryDone: (result: LibraryDone) => void;
};

/**
 * Subscribe (once) to the backend playback/download events and drive the
 * elapsed-time ticker. State lives here so `App` only wires inputs/outputs.
 *
 * `showText`, `lang` and the callbacks are read through refs so the single
 * subscription is never torn down and re-created when they change.
 */
export function usePlaybackEvents(options: PlaybackEventOptions): PlaybackEvents {
  const { showText, lang, setError, setDownloadStatus, onDownloadDone, onImportDone, onBlocked, onLibraryDone } = options;
  const [phase, setPhase] = useState<Phase>("idle");
  const [elapsed, setElapsed] = useState(0);
  const [totalMs, setTotalMs] = useState(0);
  const [prep, setPrep] = useState<{ prepared: number; total: number } | null>(null);
  const [current, setCurrent] = useState<CurrentAyah | null>(null);
  const [text, setText] = useState("");
  const playbackRef = useRef<{ start: number; total: number } | null>(null);

  const showTextRef = useRef(showText);
  const langRef = useRef(lang);
  const setErrorRef = useRef(setError);
  const setDownloadStatusRef = useRef(setDownloadStatus);
  const onDownloadDoneRef = useRef(onDownloadDone);
  const onImportDoneRef = useRef(onImportDone);
  const onBlockedRef = useRef(onBlocked);
  const onLibraryDoneRef = useRef(onLibraryDone);
  showTextRef.current = showText;
  langRef.current = lang;
  setErrorRef.current = setError;
  setDownloadStatusRef.current = setDownloadStatus;
  onDownloadDoneRef.current = onDownloadDone;
  onImportDoneRef.current = onImportDone;
  onBlockedRef.current = onBlocked;
  onLibraryDoneRef.current = onLibraryDone;

  useEffect(() => {
    // `cancelled` guards against React 19 StrictMode's mount→unmount→mount in
    // dev: a subscription that resolves after cleanup is torn down immediately
    // instead of leaking (which previously caused duplicate events in dev).
    let cancelled = false;
    const unsubs: Array<() => void> = [];
    const track = (p: Promise<() => void>) => {
      p.then((u) => (cancelled ? u() : unsubs.push(u))).catch(() => {});
    };
    const loadText = (surah: number, ayah: number) => {
      if (!showTextRef.current) return;
      invoke<string | null>("get_ayah_text", { surah, ayah })
        .then((txt) => setText(txt ?? ""))
        .catch(() => {});
    };
    track(listen<AyahEvent>("ayah_start", (e) => {
      setCurrent({ surah: e.payload.surah, ayah: e.payload.ayah });
      setPhase("listen");
      setTotalMs(e.payload.listen_ms);
      playbackRef.current = { start: performance.now(), total: e.payload.listen_ms };
      loadText(e.payload.surah, e.payload.ayah);
    }));
    track(listen<PreparingEvent>("playback_preparing", (e) => {
      setPrep({ prepared: e.payload.prepared, total: e.payload.total });
    }));
    track(listen<AyahEvent>("silence_start", (e) => {
      setPhase("repeat");
      setTotalMs(e.payload.silence_ms);
      playbackRef.current = { start: performance.now(), total: e.payload.silence_ms };
      loadText(e.payload.surah, e.payload.ayah);
    }));
    track(listen("playback_finished", () => {
      setPhase("finished");
      playbackRef.current = null;
      setElapsed(0);
    }));
    track(listen<string>("player_error", (e) => setErrorRef.current(e.payload)));
    track(listen<DownloadProgress>("download_progress", (e) => {
      const p = e.payload;
      setDownloadStatusRef.current(
        `${t(langRef.current, "downloading")} ${p.surah}:${p.ayah} (${p.done}/${p.total})`,
      );
    }));
    track(listen<{ surah: number }>("download_done", (e) => {
      onDownloadDoneRef.current(e.payload.surah);
    }));
    track(listen<ImportDone>("import_done", (e) => {
      onImportDoneRef.current(e.payload);
    }));
    track(listen<BlockedEvent>("playback_blocked", (e) => {
      onBlockedRef.current(e.payload);
    }));
    track(listen<LibraryDone>("library_done", (e) => {
      onLibraryDoneRef.current(e.payload);
    }));
    return () => {
      cancelled = true;
      unsubs.forEach((u) => {
        u();
      });
    };
  }, []);

  useEffect(() => {
    const id = setInterval(() => {
      const p = playbackRef.current;
      setElapsed(p && p.total > 0 ? Math.min(p.total, performance.now() - p.start) : 0);
    }, 200);
    return () => clearInterval(id);
  }, []);

  return {
    phase,
    elapsed,
    totalMs,
    prep,
    current,
    text,
    markPreparing: () => {
      setPrep({ prepared: 0, total: 0 });
      setPhase("preparing");
    },
    reset: () => {
      playbackRef.current = null;
      setElapsed(0);
      setPhase("idle");
    },
  };
}