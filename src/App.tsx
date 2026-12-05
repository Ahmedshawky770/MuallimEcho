import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import "./App.css";
import { t, type Lang } from "./i18n";
import NumberField from "./NumberField";
import { formatBytes } from "./format";

type Surah = { number: number; name_ar: string; ayah_count: number; revelation: string };
type Settings = {
  extra_seconds: number;
  extra_mode_percent: boolean;
  extra_percent: number;
  extra_min_floor: number;
  silent_gap_multiplier: number;
  play_basmala: boolean;
};
type TrimResult = { surah: number; ayah: number; speech_start_ms: number; speech_end_ms: number; duration_ms: number };
type AyahEvent = { surah: number; ayah: number; phase: string; listen_ms: number; silence_ms: number };
type PreparingEvent = { surah: number; ayah: number; prepared: number; total: number };
type DownloadProgress = { surah: number; ayah: number; done: number; total: number; bytes: number };
type Bookmark = { surah: number; ayah: number; note: string };
type Reciter = { id: string; name: string; builtin: boolean; preset?: boolean };
type ImportResult = { reciter_id: string; imported: number; skipped: number };
type AyahTiming = { ayah: number; start_ms: number; end_ms: number };
type Timing = { surah: number; ayahs: AyahTiming[] };
type AyahText = { ayah: number; text: string };

const BASMALA = "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ";

const norm = (s: string) => s.replace(/[\u0610-\u061A\u064B-\u065F\u0670\u06D6-\u06ED\u0640]/g, "").trim();
const surahMatches = (s: Surah, q: string) =>
  !q.trim() || norm(s.name_ar).includes(norm(q)) || String(s.number) === q.trim();

const DIAC = /[\u0610-\u061A\u064B-\u065F\u0670\u06D6-\u06ED\u0640]/;
/** Remove a leading basmala glued to the first ayah's stored text. */
const stripBasmala = (text: string): string => {
  const b = norm(BASMALA);
  if (!norm(text).startsWith(b)) return text;
  let base = 0;
  let i = 0;
  for (; i < text.length; i++) {
    if (!DIAC.test(text[i])) base++;
    if (base === b.length) { i++; break; }
  }
  while (i < text.length && DIAC.test(text[i])) i++;
  return text.slice(i).trim();
};

const mmss = (ms: number) => {
  const s = Math.max(0, Math.floor(ms / 1000));
  return `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
};

export default function App() {
  const [surahs, setSurahs] = useState<Surah[]>([]);
  const [surah, setSurah] = useState(1);
  const [from, setFrom] = useState(1);
  const [to, setTo] = useState(7);
  const [rangeRepeat, setRangeRepeat] = useState(1);
  const [volume, setVolume] = useState(1.0);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [phase, setPhase] = useState("idle");
  const [elapsed, setElapsed] = useState(0);
  const [totalMs, setTotalMs] = useState(0);
  const playbackRef = useRef<{ start: number; total: number } | null>(null);
  const [prep, setPrep] = useState<{ prepared: number; total: number } | null>(null);
  const [current, setCurrent] = useState<{ surah: number; ayah: number } | null>(null);
  const [text, setText] = useState("");
  const [showText, setShowText] = useState(true);
  const [lang, setLang] = useState<Lang>("ar");
  const [error, setError] = useState("");

  // navigation
  const [tab, setTab] = useState<"home" | "mushaf">("home");
  const [mushafAyahs, setMushafAyahs] = useState<AyahText[]>([]);
  const [fontScale, setFontScale] = useState(1);
  const [surahSearch, setSurahSearch] = useState("");
  const activeAyahRef = useRef<HTMLDivElement | null>(null);

  // downloads / storage
  const [downloadStatus, setDownloadStatus] = useState("");
  const [storageBytes, setStorageBytes] = useState<number | null>(null);

  // bookmarks
  const [bookmarks, setBookmarks] = useState<Bookmark[]>([]);
  const [note, setNote] = useState("");

  // library / reciters
  const [reciters, setReciters] = useState<Reciter[]>([]);
  const [reciterId, setReciterId] = useState("");
  const [downloaded, setDownloaded] = useState<number[]>([]);
  const [reciterName, setReciterName] = useState("");
  const [folderPath, setFolderPath] = useState("");
  const [filePaths, setFilePaths] = useState("");
  const [importMsg, setImportMsg] = useState("");

  // calibration
  const [calib, setCalib] = useState(false);
  const [calibSurah, setCalibSurah] = useState(1);
  const [calibAyah, setCalibAyah] = useState(1);
  const [trim, setTrim] = useState<TrimResult | null>(null);
  const [startMs, setStartMs] = useState(0);
  const [endMs, setEndMs] = useState(0);

  // timing calibration (whole-surah file)
  const [timingCalib, setTimingCalib] = useState(false);
  const [timing, setTiming] = useState<Timing | null>(null);

  // Refs so the event listeners (registered once) always see the latest values
  // without being torn down and re-subscribed on every toggle.
  const showTextRef = useRef(showText);
  const langRef = useRef(lang);
  showTextRef.current = showText;
  langRef.current = lang;

  useEffect(() => {
    document.documentElement.lang = lang;
    document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
  }, [lang]);

  useEffect(() => {
    invoke<Surah[]>("get_surahs").then(setSurahs).catch((e) => setError(String(e)));
    invoke<Settings>("get_settings").then(setSettings).catch((e) => setError(String(e)));
    invoke<Bookmark[]>("get_bookmarks").then(setBookmarks).catch(() => {});
    invoke<Reciter[]>("get_reciters")
      .then((list) => {
        setReciters(list);
        if (list.length > 0) setReciterId(list[0].id);
      })
      .catch((e) => setError(String(e)));
  }, []);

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
    track(listen("playback_finished", () => { setPhase("finished"); playbackRef.current = null; setElapsed(0); }));
    track(listen<string>("player_error", (e) => setError(e.payload)));
    track(listen<DownloadProgress>("download_progress", (e) => {
      const p = e.payload;
      setDownloadStatus(`${t(langRef.current, "downloading")} ${p.surah}:${p.ayah} (${p.done}/${p.total})`);
    }));
    return () => {
      cancelled = true;
      unsubs.forEach((u) => u());
    };
  }, []);

  useEffect(() => {
    const id = setInterval(() => {
      const p = playbackRef.current;
      setElapsed(p && p.total > 0 ? Math.min(p.total, performance.now() - p.start) : 0);
    }, 200);
    return () => clearInterval(id);
  }, []);

  useEffect(() => {
    if (!reciterId) return;
    invoke<number[]>("get_downloaded_surahs", { reciterId })
      .then(setDownloaded)
      .catch(() => {});
  }, [reciterId]);

  useEffect(() => {
    if (tab !== "mushaf") return;
    invoke<AyahText[]>("get_surah_ayahs", { surah })
      .then(setMushafAyahs)
      .catch((e) => setError(String(e)));
  }, [tab, surah]);

  useEffect(() => {
    if (tab === "mushaf" && current?.surah === surah) {
      activeAyahRef.current?.scrollIntoView({ block: "center", behavior: "smooth" });
    }
  }, [current, tab, surah]);

  useEffect(() => {
    if (!calib) return;
    invoke<TrimResult | null>("get_trim", { surah: calibSurah, ayah: calibAyah, reciterId })
      .then((tr) => {
        setTrim(tr);
        if (tr) {
          setStartMs(tr.speech_start_ms);
          setEndMs(tr.speech_end_ms);
        }
      })
      .catch((e) => setError(String(e)));
  }, [calib, calibSurah, calibAyah, reciterId]);

  useEffect(() => {
    if (!timingCalib) return;
    invoke<Timing | null>("get_timing", { reciterId, surah })
      .then((t) => setTiming(t))
      .catch((e) => setError(String(e)));
  }, [timingCalib, reciterId, surah]);

  const selectedSurah = surahs.find((s) => s.number === surah);

  const startRange = (s: number, f: number, tt: number) => {
    setError("");
    setPrep({ prepared: 0, total: 0 });
    setPhase("preparing");
    invoke("play_range", { req: { surah: s, from: f, to: tt, range_repeat: rangeRepeat, volume, reciter_id: reciterId } })
      .catch((e) => setError(String(e)));
  };

  const play = () => startRange(surah, from, to);

  const playAyah = (a: number) => startRange(surah, a, a);

  const isPlaying = phase === "listen" || phase === "repeat";

  const stopPlayback = () => {
    transport("stop");
    playbackRef.current = null;
    setElapsed(0);
    setPhase("idle");
  };

  const restartSurah = () => startRange(surah, 1, selectedSurah?.ayah_count ?? to);

  const toggleSurah = () => {
    if (isPlaying) {
      stopPlayback();
    } else {
      const startAyah = current?.surah === surah ? Math.max(1, current.ayah) : 1;
      startRange(surah, startAyah, selectedSurah?.ayah_count ?? to);
    }
  };

  const transport = (cmd: "pause" | "resume" | "stop") => {
    invoke(cmd).catch((e) => setError(String(e)));
  };

  const nextAyah = () => {
    if (!current) return;
    const n = current.ayah + 1;
    if (n <= to) startRange(current.surah, n, to);
    else invoke("stop").catch(() => {});
  };

  const prevAyah = () => {
    if (!current) return;
    const p = Math.max(from, current.ayah - 1);
    startRange(current.surah, p, to);
  };

  const restartAyah = () => {
    if (!current) return;
    startRange(current.surah, current.ayah, current.ayah);
  };

  const saveSettings = (next: Settings) => {
    setSettings(next);
    invoke("set_settings", { settings: next }).catch((e) => setError(String(e)));
  };

  const changeVolume = (v: number) => {
    setVolume(v);
    // Apply live so a change during playback takes effect immediately instead of
    // only on the next PlaySequence.
    invoke("set_volume", { volume: v }).catch((e) => setError(String(e)));
  };

  const saveTiming = () => {
    if (!timing) return;
    invoke("save_timing", { reciterId, timing })
      .then(() => setTimingCalib(false))
      .catch((e) => setError(String(e)));
  };

  const updateTiming = (idx: number, field: "start_ms" | "end_ms", v: number) => {
    setTiming((prev) => {
      if (!prev) return prev;
      const ayahs = prev.ayahs.map((a, i) => (i === idx ? { ...a, [field]: v } : a));
      return { ...prev, ayahs };
    });
  };

  const saveTrim = () => {
    invoke("calibrate_trim", {
      surah: calibSurah,
      ayah: calibAyah,
      speechStartMs: startMs,
      speechEndMs: endMs,
      reciterId,
    })
      .then(() => setCalib(false))
      .catch((e) => setError(String(e)));
  };

  const doDownloadSurah = () => {
    setDownloadStatus(t(lang, "downloading"));
    invoke("download_surah", { surah, reciterId })
      .then(() => {
        setDownloadStatus("");
        return invoke<number[]>("get_downloaded_surahs", { reciterId }).then(setDownloaded);
      })
      .catch((e) => {
        setError(String(e));
        setDownloadStatus("");
      });
  };

  const doDownloadAll = () => {
    setDownloadStatus(t(lang, "downloading"));
    invoke("download_all", { reciterId })
      .then(() => {
        setDownloadStatus("");
        return invoke<number[]>("get_downloaded_surahs", { reciterId }).then(setDownloaded);
      })
      .catch((e) => {
        setError(String(e));
        setDownloadStatus("");
      });
  };

  const refreshStorage = () => {
    invoke<number>("storage_size").then(setStorageBytes).catch((e) => setError(String(e)));
  };

  const deleteAudio = () => {
    if (!window.confirm(t(lang, "deleteConfirm"))) return;
    invoke("delete_audio")
      .then(() => {
        setStorageBytes(0);
        setDownloadStatus("");
      })
      .catch((e) => setError(String(e)));
  };

  const pickFolder = async () => {
    try {
      const dir = await open({ directory: true, multiple: false });
      if (dir) setFolderPath(String(dir));
    } catch (e) {
      setError(String(e));
    }
  };

  const pickFiles = async () => {
    try {
      const files = await open({ directory: false, multiple: true });
      if (files) setFilePaths(JSON.stringify(Array.isArray(files) ? files : [files]));
    } catch (e) {
      setError(String(e));
    }
  };

  const pickTiming = async () => {
    try {
      const file = await open({
        directory: false,
        multiple: false,
        filters: [{ name: "JSON", extensions: ["json"] }],
      });
      if (!file || !reciterId) return;
      const res = await invoke<Timing>("import_timing", { reciterId, path: String(file) });
      setImportMsg(`${t(lang, "timingImported")} (${t(lang, "surah")} ${res.surah}, ${res.ayahs.length} ${t(lang, "ayah")})`);
    } catch (e) {
      setError(String(e));
    }
  };

  const doAddReciter = () => {
    if (!reciterName.trim() || !folderPath.trim()) return;
    setImportMsg(`${t(lang, "import")}…`);
    invoke<ImportResult>("add_reciter", { name: reciterName.trim(), folder: folderPath.trim() })
      .then((res) => {
        setImportMsg(
          `${t(lang, "reciterAdded")} (${t(lang, "imported")}: ${res.imported}, ${t(lang, "skipped")}: ${res.skipped})`,
        );
        setReciterName("");
        setFolderPath("");
        return invoke<Reciter[]>("get_reciters").then((list) => {
          setReciters(list);
          setReciterId(res.reciter_id);
        });
      })
      .catch((e) => {
        setError(String(e));
        setImportMsg("");
      });
  };

  const doImportSurahs = () => {
    if (!reciterId || !filePaths.trim()) return;
    let paths: string[];
    try {
      const parsed = JSON.parse(filePaths);
      paths = Array.isArray(parsed) ? parsed.map(String) : [String(parsed)];
    } catch {
      // Fallback for a plain comma-separated list (paths without commas).
      paths = filePaths.split(",").map((p) => p.trim()).filter(Boolean);
    }
    paths = paths.map((p) => p.trim()).filter(Boolean);
    if (paths.length === 0) return;
    setImportMsg(`${t(lang, "import")}…`);
    invoke<ImportResult>("import_surahs", { reciterId, paths })
      .then((res) => {
        setImportMsg(`${t(lang, "imported")}: ${res.imported}, ${t(lang, "skipped")}: ${res.skipped}`);
        setFilePaths("");
      })
      .catch((e) => {
        setError(String(e));
        setImportMsg("");
      });
  };

  const doDeleteReciter = () => {
    if (!reciterId) return;
    const rec = reciters.find((r) => r.id === reciterId);
    if (rec?.builtin || rec?.preset) return;
    if (!window.confirm(`${t(lang, "deleteReciter")}؟`)) return;
    invoke("delete_reciter", { reciterId })
      .then(() =>
        invoke<Reciter[]>("get_reciters").then((list) => {
          setReciters(list);
          setReciterId(list[0]?.id ?? "");
        }),
      )
      .catch((e) => setError(String(e)));
  };

  const addBookmark = () => {
    if (!current) return;
    invoke("add_bookmark", { surah: current.surah, ayah: current.ayah, note })
      .then(() => {
        setNote("");
        return invoke<Bookmark[]>("get_bookmarks").then(setBookmarks);
      })
      .catch((e) => setError(String(e)));
  };

  const clearBookmarks = () => {
    if (!window.confirm(`${t(lang, "deleteBookmarks")}؟`)) return;
    invoke("delete_bookmarks")
      .then(() => setBookmarks([]))
      .catch((e) => setError(String(e)));
  };

  const removeBookmark = (i: number) => {
    invoke("delete_bookmark", { index: i })
      .then(() => invoke<Bookmark[]>("get_bookmarks").then(setBookmarks))
      .catch((e) => setError(String(e)));
  };

  if (timingCalib) {
    return (
      <div className="app">
        <header><h1>{t(lang, "timingCalib")}</h1></header>
        {error && <div className="error">{error}</div>}
        <section className="controls">
          <NumberField label={t(lang, "surah")} value={surah} min={1} max={114} onCommit={setSurah} />
          <button onClick={() => setTimingCalib(false)}>{t(lang, "back")}</button>
        </section>
        {timing ? (
          <section className="settings">
            {timing.ayahs.map((a, i) => (
              <div key={a.ayah} className="row">
                <span>{t(lang, "ayah")} {a.ayah}</span>
                <NumberField label={t(lang, "startMs")} value={a.start_ms} min={0} onCommit={(v) => updateTiming(i, "start_ms", v)} />
                <NumberField label={t(lang, "endMs")} value={a.end_ms} min={0} onCommit={(v) => updateTiming(i, "end_ms", v)} />
              </div>
            ))}
            <button onClick={saveTiming}>{t(lang, "save")}</button>
          </section>
        ) : (
          <section className="settings">
            <div className="muted">{t(lang, "noTiming")}</div>
          </section>
        )}
      </div>
    );
  }

  if (calib) {
    return (
      <div className="app">
        <header><h1>{t(lang, "calibTitle")}</h1></header>
        {error && <div className="error">{error}</div>}
        <section className="controls">
          <NumberField label={t(lang, "surah")} value={calibSurah} min={1} max={114} onCommit={setCalibSurah} />
          <NumberField label={t(lang, "ayah")} value={calibAyah} min={1} onCommit={setCalibAyah} />
          <button onClick={() => setCalib(false)}>{t(lang, "back")}</button>
        </section>
        <section className="settings">
          <NumberField label={t(lang, "startMs")} value={startMs} min={0} onCommit={setStartMs} />
          <NumberField label={t(lang, "endMs")} value={endMs} min={0} onCommit={setEndMs} />
          {trim && <div>{t(lang, "duration")}: {trim.duration_ms}</div>}
          <button onClick={saveTrim}>{t(lang, "save")}</button>
        </section>
      </div>
    );
  }

  return (
    <div className="app">
      <header><h1>{t(lang, "title")}</h1></header>
      {error && <div className="error">{error}</div>}

      <main className="content">
      {tab === "mushaf" ? (
        <section className="mushaf">
          <div className="mushaf-toolbar">
            <input
              className="search"
              type="text"
              placeholder={t(lang, "search")}
              value={surahSearch}
              onChange={(e) => setSurahSearch(e.target.value)}
            />
            <select value={reciterId} onChange={(e) => setReciterId(e.target.value)}>
              {reciters.length === 0 && <option value="">{t(lang, "noReciters")}</option>}
              {reciters.map((r) => (
                <option key={r.id} value={r.id}>{r.name}</option>
              ))}
            </select>
            <select value={surah} onChange={(e) => {
              const n = Number(e.target.value);
              setSurah(n);
              const s = surahs.find((x) => x.number === n);
              if (s) { setFrom(1); setTo(s.ayah_count); }
            }}>
              {surahs.filter((s) => surahMatches(s, surahSearch)).map((s) => (
                <option key={s.number} value={s.number}>{s.number}. {s.name_ar}{downloaded.includes(s.number) ? " ✓" : ""}</option>
              ))}
            </select>
            <div className="mushaf-tools">
              <button className="surah-play" aria-label={isPlaying ? t(lang, "stop") : t(lang, "play")} onClick={toggleSurah}>
                {isPlaying ? "■" : "▶"}
              </button>
              <button aria-label={t(lang, "restart")} onClick={restartSurah}>↻</button>
              <button onClick={() => setFontScale((v) => Math.max(0.7, +(v - 0.1).toFixed(2)))}>A−</button>
              <button onClick={() => setFontScale((v) => Math.min(1.8, +(v + 0.1).toFixed(2)))}>A+</button>
            </div>
          </div>
          <div className="surah-strip" dir="rtl">
            {surahs.filter((s) => surahMatches(s, surahSearch)).map((s) => (
              <button
                key={s.number}
                className={s.number === surah ? "active" : ""}
                onClick={() => { setSurah(s.number); setFrom(1); setTo(s.ayah_count); }}
              >{s.name_ar.replace(/^سُورَةُ\s*/, "")}</button>
            ))}
          </div>
          {surah !== 1 && surah !== 9 && <div className="basmala">{BASMALA}</div>}
          <div className="ayahs">
            {mushafAyahs.map((a) => (
              <div
                key={a.ayah}
                ref={current?.surah === surah && current?.ayah === a.ayah ? activeAyahRef : undefined}
                className={`ayah ${current?.surah === surah && current?.ayah === a.ayah ? "active" : ""}`}
              >
                <span className="ayah-num">{a.ayah}</span>
                <p className="ayah-text" style={{ fontSize: `${24 * fontScale}px` }}>
                  {surah === 1 ? a.text : stripBasmala(a.text)}
                </p>
                <button className="ayah-play" onClick={() => playAyah(a.ayah)}>{t(lang, "playAyah")}</button>
              </div>
            ))}
          </div>
        </section>
      ) : (
      <>
      <section className="controls">
        <input
          className="search"
          type="text"
          placeholder={t(lang, "search")}
          value={surahSearch}
          onChange={(e) => setSurahSearch(e.target.value)}
        />
        <label>
          {t(lang, "surah")}
          <select value={surah} onChange={(e) => {
            const n = Number(e.target.value);
            setSurah(n);
            const s = surahs.find((x) => x.number === n);
            if (s) {
              setFrom(1);
              setTo(s.ayah_count);
            }
          }}>
            {surahs.filter((s) => surahMatches(s, surahSearch)).map((s) => (
              <option key={s.number} value={s.number}>{s.number}. {s.name_ar}{downloaded.includes(s.number) ? " ✓" : ""}</option>
            ))}
          </select>
        </label>
        <NumberField label={t(lang, "from")} value={from} min={1} max={selectedSurah?.ayah_count ?? 1} onCommit={setFrom} />
        <NumberField label={t(lang, "to")} value={to} min={1} max={selectedSurah?.ayah_count ?? 1} onCommit={setTo} />
        <button onClick={play}>{t(lang, "play")}</button>
        <button onClick={() => transport("pause")}>{t(lang, "pause")}</button>
        <button onClick={() => transport("resume")}>{t(lang, "resume")}</button>
        <button onClick={stopPlayback}>{t(lang, "stop")}</button>
        <button onClick={prevAyah}>{t(lang, "prev")}</button>
        <button onClick={nextAyah}>{t(lang, "next")}</button>
        <button onClick={restartAyah}>{t(lang, "restart")}</button>
        <button onClick={() => setCalib(true)}>{t(lang, "calibrate")}</button>
        <button onClick={() => setTimingCalib(true)}>{t(lang, "timingCalib")}</button>
        <button onClick={() => setLang(lang === "ar" ? "en" : "ar")}>{lang === "ar" ? "EN" : "AR"}</button>
      </section>

      <section className="settings">
        <h3>{t(lang, "settings")}</h3>
        <NumberField
          label={t(lang, "extra")}
          value={settings?.extra_seconds ?? 0}
          step={0.5}
          min={0}
          onCommit={(v) => settings && saveSettings({ ...settings, extra_seconds: v })}
        />
        <label>
          <input
            type="checkbox"
            checked={settings?.extra_mode_percent ?? false}
            onChange={(e) => settings && saveSettings({ ...settings, extra_mode_percent: e.target.checked })}
          />
          {t(lang, "extraPercentMode")}
        </label>
        {(settings?.extra_mode_percent ?? false) && (
          <>
            <NumberField
              label={t(lang, "extraPercent")}
              value={settings?.extra_percent ?? 0.3}
              step={0.05}
              min={0}
              onCommit={(v) => settings && saveSettings({ ...settings, extra_percent: v })}
            />
            <NumberField
              label={t(lang, "extraMinFloor")}
              value={settings?.extra_min_floor ?? 1}
              step={0.5}
              min={0}
              onCommit={(v) => settings && saveSettings({ ...settings, extra_min_floor: v })}
            />
          </>
        )}
        <NumberField
          label={t(lang, "gapMultiplier")}
          value={settings?.silent_gap_multiplier ?? 1}
          step={0.1}
          min={0}
          max={3}
          onCommit={(v) => settings && saveSettings({ ...settings, silent_gap_multiplier: v })}
        />
        <NumberField
          label={t(lang, "repeatCount")}
          value={rangeRepeat}
          step={1}
          min={0}
          max={100}
          onCommit={setRangeRepeat}
        />
        <NumberField
          label={t(lang, "volume")}
          value={volume}
          step={0.1}
          min={0}
          max={1}
          onCommit={changeVolume}
        />
        <label>
          <input type="checkbox" checked={settings?.play_basmala ?? true}
            onChange={(e) => settings && saveSettings({ ...settings, play_basmala: e.target.checked })} />
          {t(lang, "basmala")}
        </label>
        <label>
          <input type="checkbox" checked={showText} onChange={(e) => setShowText(e.target.checked)} />
          {t(lang, "showText")}
        </label>
      </section>

      <section className="settings">
        <h3>{t(lang, "library")}</h3>
        <select value={reciterId} onChange={(e) => setReciterId(e.target.value)}>
          {reciters.length === 0 && <option value="">{t(lang, "noReciters")}</option>}
          {reciters.map((r) => (
            <option key={r.id} value={r.id}>{r.name}</option>
          ))}
        </select>
        <button onClick={doDeleteReciter} disabled={!!reciters.find((r) => r.id === reciterId && (r.builtin || r.preset))}>{t(lang, "deleteReciter")}</button>
      </section>

      <section className="settings">
        <h3>{t(lang, "addReciter")}</h3>
        <input
          type="text"
          placeholder={t(lang, "reciterName")}
          value={reciterName}
          onChange={(e) => setReciterName(e.target.value)}
        />
        <button onClick={pickFolder}>{t(lang, "folderPath")}</button>
        {folderPath && <div className="muted">{folderPath}</div>}
        <button onClick={doAddReciter}>{t(lang, "import")}</button>
      </section>

      <section className="settings">
        <h3>{t(lang, "addSurahs")}</h3>
        <button onClick={pickFiles}>{t(lang, "filePaths")}</button>
        {filePaths && <div className="muted">{filePaths}</div>}
        <button onClick={doImportSurahs}>{t(lang, "import")}</button>
        {importMsg && <div className="muted">{importMsg}</div>}
      </section>

      <section className="settings">
        <h3>{t(lang, "importTiming")}</h3>
        <button onClick={pickTiming}>{t(lang, "importTiming")}</button>
      </section>

      <section className="settings">
        <h3>{t(lang, "download")}</h3>
        <button onClick={doDownloadSurah}>{t(lang, "download")}</button>
        <button onClick={doDownloadAll}>{t(lang, "downloadAll")}</button>
        {downloadStatus && <div className="muted">{downloadStatus}</div>}
      </section>

      <section className="settings">
        <h3>{t(lang, "storage")}</h3>
        <button onClick={refreshStorage}>{t(lang, "storageSize")}</button>
        <button onClick={deleteAudio}>{t(lang, "delete")}</button>
        {storageBytes !== null && (
          <div className="muted">{t(lang, "storageSize")}: {formatBytes(storageBytes)}</div>
        )}
      </section>

      <section className="settings">
        <h3>{t(lang, "bookmarks")}</h3>
        <div className="row">
          <input
            type="text"
            placeholder={t(lang, "note")}
            value={note}
            onChange={(e) => setNote(e.target.value)}
          />
          <button onClick={addBookmark} disabled={!current}>{t(lang, "addBookmark")}</button>
          <button onClick={clearBookmarks} disabled={bookmarks.length === 0}>{t(lang, "deleteBookmarks")}</button>
        </div>
        {bookmarks.length === 0 ? (
          <div className="muted">{t(lang, "noBookmarks")}</div>
        ) : (
          <ul className="bookmarks">
            {bookmarks.map((b, i) => (
              <li key={`${b.surah}:${b.ayah}:${i}`}>
                <button className="bm-del" aria-label="×" onClick={() => removeBookmark(i)}>×</button>
                <span>
                  {surahs.find((s) => s.number === b.surah)?.name_ar.replace(/^سُورَةُ\s*/, "") ?? b.surah} — {t(lang, "ayah")} {b.ayah}
                  {b.note ? ` — ${b.note}` : ""}
                </span>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="settings">
        <h3>{t(lang, "about")}</h3>
        <p>{t(lang, "aboutText")}</p>
      </section>
      </>
      )}
      </main>

      <div className="nowbar">
        <span className="phase-label">
          {phase === "idle" ? ""
            : phase === "listen" ? t(lang, "listen")
            : phase === "repeat" ? t(lang, "repeat")
            : phase === "preparing" ? `${t(lang, "preparing")}${prep && prep.total > 0 ? ` (${prep.prepared}/${prep.total})` : ""}`
            : phase === "finished" ? t(lang, "finished")
            : phase}
        </span>
        {current && (
          <span className="current">{t(lang, "surah")} {current.surah} {t(lang, "ayah")} {current.ayah}</span>
        )}
        <div className="timeline" dir="ltr">
          <span className="time">{mmss(elapsed)} / {mmss(totalMs)}</span>
          <div className="bar">
            <div className="fill" style={{ width: `${totalMs > 0 ? Math.min(100, (elapsed / totalMs) * 100) : 0}%` }} />
          </div>
        </div>
      </div>
      {showText && text && <div className="nowtext">{text}</div>}

      <nav className="tabbar">
        <button className={tab === "home" ? "active" : ""} onClick={() => setTab("home")}>{t(lang, "home")}</button>
        <button className={tab === "mushaf" ? "active" : ""} onClick={() => setTab("mushaf")}>{t(lang, "mushaf")}</button>
      </nav>
    </div>
  );
}