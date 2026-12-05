import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import "./App.css";
import { t, type Lang } from "./i18n";
import type {
  AyahText,
  Bookmark,
  ImportDone,
  Reciter,
  Settings,
  Surah,
  Timing,
  TrimResult,
} from "./types";
import { usePlaybackEvents } from "./hooks/usePlaybackEvents";
import NowBar from "./components/NowBar";
import TabBar, { type Tab } from "./components/TabBar";
import MushafView from "./components/MushafView";
import HomeView from "./components/HomeView";
import TrimCalibration from "./components/TrimCalibration";
import TimingCalibration from "./components/TimingCalibration";
import Toast, { type ToastData, type ToastKind } from "./components/Toast";

export default function App() {
  const [surahs, setSurahs] = useState<Surah[]>([]);
  const [surah, setSurah] = useState(1);
  const [from, setFrom] = useState(1);
  const [to, setTo] = useState(7);
  const [rangeRepeat, setRangeRepeat] = useState(1);
  const [volume, setVolume] = useState(1.0);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [paused, setPaused] = useState(false);
  const [showText, setShowText] = useState(true);
  const [lang, setLang] = useState<Lang>("ar");
  const [error, setError] = useState("");
  const [toast, setToast] = useState<ToastData | null>(null);
  const notify = (msg: string, kind: ToastKind = "ok") => setToast({ id: Date.now(), msg, kind });

  // navigation
  const [tab, setTab] = useState<Tab>("home");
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

  // Fired by the backend once a background download finishes.
  const handleDownloadDone = () => {
    setDownloadStatus("");
    notify(t(lang, "downloadDone"));
    invoke<number[]>("get_downloaded_surahs", { reciterId }).then(setDownloaded).catch(() => {});
  };

  // Fired by the backend once a background import finishes.
  const handleImportDone = (r: ImportDone) => {
    invoke<Reciter[]>("get_reciters").then(setReciters).catch(() => {});
    if (r.kind === "add") {
      setReciterId(r.reciter_id);
      setReciterName("");
      setFolderPath("");
    }
    setImportMsg(
      `${t(lang, r.kind === "add" ? "reciterAdded" : "imported")} (${t(lang, "imported")}: ${r.imported}, ${t(lang, "skipped")}: ${r.skipped})`,
    );
  };

  const playback = usePlaybackEvents({
    showText,
    lang,
    setError,
    setDownloadStatus,
    onDownloadDone: handleDownloadDone,
    onImportDone: handleImportDone,
  });
  const { phase, elapsed, totalMs, prep, current, text, markPreparing, reset } = playback;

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
      .then((tm) => setTiming(tm))
      .catch((e) => setError(String(e)));
  }, [timingCalib, reciterId, surah]);

  const selectedSurah = surahs.find((s) => s.number === surah);

  // Selecting a surah resets the ayah range to the whole surah.
  const selectSurah = (n: number) => {
    setSurah(n);
    const s = surahs.find((x) => x.number === n);
    if (s) {
      setFrom(1);
      setTo(s.ayah_count);
    }
  };

  const startRange = (s: number, f: number, tt: number) => {
    setError("");
    setPaused(false);
    markPreparing();
    return invoke("play_range", { req: { surah: s, from: f, to: tt, range_repeat: rangeRepeat, volume, reciter_id: reciterId } })
      .catch((e) => setError(String(e)));
  };

  const play = () => startRange(surah, from, to);
  const playAyah = (a: number) => startRange(surah, a, a);

  const isPlaying = (phase === "listen" || phase === "repeat") && !paused;

  const stopPlayback = () => {
    setPaused(false);
    reset();
    return transport("stop");
  };

  const restartSurah = () => startRange(surah, 1, selectedSurah?.ayah_count ?? to);

  const toggleSurah = () => {
    if (isPlaying) {
      return stopPlayback();
    }
    const startAyah = current?.surah === surah ? Math.max(1, current.ayah) : 1;
    return startRange(surah, startAyah, selectedSurah?.ayah_count ?? to);
  };

  const transport = (cmd: "pause" | "resume" | "stop") => {
    if (cmd === "pause") setPaused(true);
    else if (cmd === "resume") setPaused(false);
    return invoke(cmd).catch((e) => setError(String(e)));
  };

  const nextAyah = () => {
    if (!current) return;
    const n = current.ayah + 1;
    if (n <= to) return startRange(current.surah, n, to);
    return invoke("stop").catch(() => {});
  };

  const prevAyah = () => {
    if (!current) return;
    const p = Math.max(from, current.ayah - 1);
    return startRange(current.surah, p, to);
  };

  const restartAyah = () => {
    if (!current) return;
    return startRange(current.surah, current.ayah, current.ayah);
  };

  const saveSettings = (next: Settings) => {
    setSettings(next);
    return invoke("set_settings", { settings: next }).catch((e) => setError(String(e)));
  };

  const changeVolume = (v: number) => {
    setVolume(v);
    // Apply live so a change during playback takes effect immediately instead of
    // only on the next PlaySequence.
    return invoke("set_volume", { volume: v }).catch((e) => setError(String(e)));
  };

  const saveTiming = () => {
    if (!timing) return;
    return invoke("save_timing", { reciterId, timing })
      .then(() => {
        setTimingCalib(false);
        notify(t(lang, "timingsSaved"));
      })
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
    return invoke("calibrate_trim", {
      surah: calibSurah,
      ayah: calibAyah,
      speechStartMs: startMs,
      speechEndMs: endMs,
      reciterId,
    })
      .then(() => {
        setCalib(false);
        notify(t(lang, "trimSaved"));
      })
      .catch((e) => setError(String(e)));
  };

  // Downloads run in the background (spawn-and-return); progress arrives via
  // `download_progress` and completion via `download_done` (see handleDownloadDone).
  const doDownloadSurah = () => {
    setDownloadStatus(t(lang, "downloading"));
    return invoke("download_surah", { surah, reciterId }).catch((e) => {
      setError(String(e));
      setDownloadStatus("");
    });
  };

  const doDownloadAll = () => {
    setDownloadStatus(t(lang, "downloading"));
    return invoke("download_all", { reciterId }).catch((e) => {
      setError(String(e));
      setDownloadStatus("");
    });
  };

  const refreshStorage = () => {
    return invoke<number>("storage_size").then(setStorageBytes).catch((e) => setError(String(e)));
  };

  const deleteAudio = () => {
    if (!window.confirm(t(lang, "deleteConfirm"))) return;
    return invoke("delete_audio")
      .then(() => {
        setStorageBytes(0);
        setDownloadStatus("");
        notify(t(lang, "audioDeleted"));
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
      notify(t(lang, "timingImported"));
    } catch (e) {
      setError(String(e));
    }
  };

  // Imports run in the background (spawn-and-return); completion arrives via
  // `import_done` (see handleImportDone).
  const doAddReciter = () => {
    if (!reciterName.trim() || !folderPath.trim()) return;
    setImportMsg(`${t(lang, "import")}…`);
    return invoke("add_reciter", { name: reciterName.trim(), folder: folderPath.trim() }).catch(
      (e) => {
        setError(String(e));
        setImportMsg("");
      },
    );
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
    return invoke("import_surahs", { reciterId, paths }).catch((e) => {
      setError(String(e));
      setImportMsg("");
    });
  };

  const doDeleteReciter = () => {
    if (!reciterId) return;
    const rec = reciters.find((r) => r.id === reciterId);
    if (rec?.builtin || rec?.preset) return;
    if (!window.confirm(`${t(lang, "deleteReciter")}؟`)) return;
    return invoke("delete_reciter", { reciterId })
      .then(() =>
        invoke<Reciter[]>("get_reciters").then((list) => {
          setReciters(list);
          setReciterId(list[0]?.id ?? "");
        }),
      )
      .then(() => notify(t(lang, "reciterDeleted")))
      .catch((e) => setError(String(e)));
  };

  const addBookmark = () => {
    if (!current) return;
    return invoke("add_bookmark", { surah: current.surah, ayah: current.ayah, note })
      .then(() => {
        setNote("");
        notify(t(lang, "bookmarkAdded"));
        return invoke<Bookmark[]>("get_bookmarks").then(setBookmarks);
      })
      .catch((e) => setError(String(e)));
  };

  const clearBookmarks = () => {
    if (!window.confirm(`${t(lang, "deleteBookmarks")}؟`)) return;
    return invoke("delete_bookmarks")
      .then(() => {
        setBookmarks([]);
        notify(t(lang, "bookmarksCleared"));
      })
      .catch((e) => setError(String(e)));
  };

  const removeBookmark = (i: number) => {
    return invoke("delete_bookmark", { index: i })
      .then(() => invoke<Bookmark[]>("get_bookmarks").then(setBookmarks))
      .then(() => notify(t(lang, "bookmarkRemoved")))
      .catch((e) => setError(String(e)));
  };

  if (timingCalib) {
    return (
      <>
        <TimingCalibration
          lang={lang}
          error={error}
          surah={surah}
          onSurah={setSurah}
          timing={timing}
          onUpdate={updateTiming}
          onBack={() => setTimingCalib(false)}
          onSave={saveTiming}
        />
        <Toast toast={toast} onClose={() => setToast(null)} />
      </>
    );
  }

  if (calib) {
    return (
      <>
        <TrimCalibration
          lang={lang}
          error={error}
          surah={calibSurah}
          ayah={calibAyah}
          onSurah={setCalibSurah}
          onAyah={setCalibAyah}
          startMs={startMs}
          endMs={endMs}
          onStartMs={setStartMs}
          onEndMs={setEndMs}
          trim={trim}
          onBack={() => setCalib(false)}
          onSave={saveTrim}
        />
        <Toast toast={toast} onClose={() => setToast(null)} />
      </>
    );
  }

  return (
    <div className="app">
      <header><h1>{t(lang, "title")}</h1></header>
      {error && <div className="error">{error}</div>}

      <main className="content">
        {tab === "mushaf" ? (
          <MushafView
            lang={lang}
            surahs={surahs}
            surah={surah}
            onSelectSurah={selectSurah}
            surahSearch={surahSearch}
            onSearch={setSurahSearch}
            reciters={reciters}
            reciterId={reciterId}
            onReciter={setReciterId}
            downloaded={downloaded}
            isPlaying={isPlaying}
            onToggleSurah={toggleSurah}
            onRestartSurah={restartSurah}
            fontScale={fontScale}
            onFontScale={setFontScale}
            ayahs={mushafAyahs}
            current={current}
            activeAyahRef={activeAyahRef}
            onPlayAyah={playAyah}
          />
        ) : (
          <HomeView
            lang={lang}
            onToggleLang={() => setLang(lang === "ar" ? "en" : "ar")}
            surahs={surahs}
            surah={surah}
            onSelectSurah={selectSurah}
            surahSearch={surahSearch}
            onSearch={setSurahSearch}
            downloaded={downloaded}
            selectedSurah={selectedSurah}
            from={from}
            onFrom={setFrom}
            to={to}
            onTo={setTo}
            onPlay={play}
            onRestartAyah={restartAyah}
            settings={settings}
            onSaveSettings={saveSettings}
            rangeRepeat={rangeRepeat}
            onRangeRepeat={setRangeRepeat}
            volume={volume}
            onVolume={changeVolume}
            showText={showText}
            onShowText={setShowText}
            reciters={reciters}
            reciterId={reciterId}
            onReciter={setReciterId}
            onDeleteReciter={doDeleteReciter}
            reciterName={reciterName}
            onReciterName={setReciterName}
            onPickFolder={pickFolder}
            folderPath={folderPath}
            onAddReciter={doAddReciter}
            onPickFiles={pickFiles}
            filePaths={filePaths}
            onImportSurahs={doImportSurahs}
            importMsg={importMsg}
            onPickTiming={pickTiming}
            onDownloadSurah={doDownloadSurah}
            onDownloadAll={doDownloadAll}
            downloadStatus={downloadStatus}
            onRefreshStorage={refreshStorage}
            onDeleteAudio={deleteAudio}
            storageBytes={storageBytes}
            bookmarks={bookmarks}
            current={current}
            note={note}
            onNote={setNote}
            onAddBookmark={addBookmark}
            onClearBookmarks={clearBookmarks}
            onRemoveBookmark={removeBookmark}
            onCalibrate={() => setCalib(true)}
            onTimingCalib={() => setTimingCalib(true)}
          />
        )}
      </main>

      <NowBar
        lang={lang}
        phase={phase}
        prep={prep}
        current={current}
        elapsed={elapsed}
        totalMs={totalMs}
        isPlaying={isPlaying}
        paused={paused}
        onPrev={prevAyah}
        onPlay={play}
        onPause={() => transport("pause")}
        onResume={() => transport("resume")}
        onNext={nextAyah}
      />
      {showText && text && <div className="nowtext">{text}</div>}

      <TabBar lang={lang} tab={tab} onChange={setTab} />
      <Toast toast={toast} onClose={() => setToast(null)} />
    </div>
  );
}