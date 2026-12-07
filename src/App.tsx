import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import "./App.css";
import { t, type Lang } from "./i18n";
import type {
  AyahText,
  Bookmark,
  ImportDone,
  ImportReport,
  LibraryDone,
  Reciter,
  ScanReport,
  Settings,
  Surah,
  Timing,
  TrimResult,
} from "./types";
import { usePlaybackEvents } from "./hooks/usePlaybackEvents";
import { useKeyboardShortcuts } from "./hooks/useKeyboardShortcuts";
import NowBar from "./components/NowBar";
import TabBar, { type Tab } from "./components/TabBar";
import MushafView from "./components/MushafView";
import HomeView from "./components/HomeView";
import TrimCalibration from "./components/TrimCalibration";
import TimingCalibration from "./components/TimingCalibration";
import TapMark from "./components/TapMark";
import BlockedDialog from "./components/BlockedDialog";
import ConfirmDialog from "./components/ConfirmDialog";
import ShortcutsDialog from "./components/ShortcutsDialog";
import Button from "./components/Button";
import Toast, { type ToastData, type ToastKind } from "./components/Toast";

type ConfirmState = {
  title: string;
  message?: string;
  confirmLabel?: string;
  danger?: boolean;
  action: () => void | Promise<void>;
} | null;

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
  const [scanReport, setScanReport] = useState<ScanReport | null>(null);
  const [needsTiming, setNeedsTiming] = useState<number[]>([]);
  const [tapMark, setTapMark] = useState<{ reciterId: string; surah: number } | null>(null);
  const [blockedSurah, setBlockedSurah] = useState<number | null>(null);
  const [importReport, setImportReport] = useState<ImportReport | null>(null);

  // dialogs / overlays
  const [confirm, setConfirm] = useState<ConfirmState>(null);
  const [showShortcuts, setShowShortcuts] = useState(false);

  // waveform for the NowBar (per current ayah)
  const [waveform, setWaveform] = useState<number[]>([]);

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

  // Fired by the backend once a full-library backup/restore finishes.
  const handleLibraryDone = (r: LibraryDone) => {
    setDownloadStatus("");
    notify(r.kind === "export" ? t(lang, "backupDone") : t(lang, "restoreDone"));
    invoke<Reciter[]>("get_reciters").then(setReciters).catch(() => {});
    if (reciterId) {
      invoke<number[]>("get_downloaded_surahs", { reciterId }).then(setDownloaded).catch(() => {});
    }
    invoke<number>("storage_size").then(setStorageBytes).catch(() => {});
  };

  const playback = usePlaybackEvents({
    showText,
    lang,
    setError,
    setDownloadStatus,
    onDownloadDone: handleDownloadDone,
    onImportDone: handleImportDone,
    onLibraryDone: handleLibraryDone,
    onBlocked: (e) => setBlockedSurah(e.surah),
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
    invoke<number[]>("needs_timing_surahs", { reciterId })
      .then(setNeedsTiming)
      .catch(() => {});
    invoke<ImportReport>("import_report", { reciterId })
      .then(setImportReport)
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

  const startRange = (s: number, f: number, tt: number, force = false) => {
    setError("");
    setPaused(false);
    markPreparing();
    return invoke("play_range", { req: { surah: s, from: f, to: tt, range_repeat: rangeRepeat, volume, reciter_id: reciterId, force } })
      .catch((e) => setError(String(e)));
  };

  const play = () => startRange(surah, from, to);
  const playAyah = (a: number) => startRange(surah, a, a);

  const isPlaying = (phase === "listen" || phase === "repeat") && !paused;

  const stopPlayback = () => {
    setPaused(false);
    setWaveform([]);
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
    setConfirm({
      title: t(lang, "deleteAudioTitle"),
      message: t(lang, "deleteAudioMsg"),
      confirmLabel: t(lang, "confirmDelete"),
      danger: true,
      action: () =>
        invoke("delete_audio")
          .then(() => {
            setStorageBytes(0);
            setDownloadStatus("");
            notify(t(lang, "audioDeleted"));
          })
          .catch((e) => setError(String(e))),
    });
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

  // Full-library backup (export) to a user-chosen .zip.
  const doBackup = async () => {
    try {
      const path = await save({ filters: [{ name: "ZIP", extensions: ["zip"] }] });
      if (!path) return;
      setDownloadStatus(t(lang, "backingUp"));
      await invoke("export_library", { path: String(path) });
    } catch (e) {
      setError(String(e));
      setDownloadStatus("");
    }
  };

  // Full-library restore (import) from a user-chosen .zip.
  const doRestore = async () => {
    try {
      const file = await open({
        directory: false,
        multiple: false,
        filters: [{ name: "ZIP", extensions: ["zip"] }],
      });
      if (!file) return;
      setDownloadStatus(t(lang, "restoring"));
      await invoke("import_library", { path: String(file) });
    } catch (e) {
      setError(String(e));
      setDownloadStatus("");
    }
  };

  // Pick a folder and classify its contents (no copy) — Phase 1 detection.
  const doScanFolder = async () => {
    try {
      const dir = await open({ directory: true, multiple: false });
      if (!dir) return;
      const report = await invoke<ScanReport>("scan_import_folder", { path: String(dir) });
      setScanReport(report);
    } catch (e) {
      setError(String(e));
    }
  };

  const startTapMark = (s: number) => setTapMark({ reciterId, surah: s });
  const onTapSaved = () => {
    setTapMark(null);
    invoke<number[]>("needs_timing_surahs", { reciterId }).then(setNeedsTiming).catch(() => {});
  };

  const doExportTimings = async () => {
    try {
      const path = await save({ filters: [{ name: "JSON", extensions: ["json"] }] });
      if (!path) return;
      const n = await invoke<number>("export_timings", { reciterId, path: String(path) });
      notify(`${t(lang, "exported")} (${n})`);
    } catch (e) {
      setError(String(e));
    }
  };

  // Pick a `.zip` audio pack (downloaded/transfered offline) and import it.
  const pickZip = async () => {
    try {
      const file = await open({
        directory: false,
        multiple: false,
        filters: [{ name: "ZIP", extensions: ["zip"] }],
      });
      if (!file) return;
      const path = String(file);
      const name =
        reciterName.trim() || path.split(/[\\/]/).pop()?.replace(/\.zip$/i, "") || "reciter";
      setImportMsg(`${t(lang, "import")}…`);
      await invoke("add_reciter_archive", { name, path });
    } catch (e) {
      setError(String(e));
      setImportMsg("");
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
    setConfirm({
      title: t(lang, "deleteReciterTitle"),
      message: t(lang, "deleteReciterMsg"),
      confirmLabel: t(lang, "confirmDelete"),
      danger: true,
      action: () =>
        invoke("delete_reciter", { reciterId })
          .then(() =>
            invoke<Reciter[]>("get_reciters").then((list) => {
              setReciters(list);
              setReciterId(list[0]?.id ?? "");
            }),
          )
          .then(() => notify(t(lang, "reciterDeleted")))
          .catch((e) => setError(String(e))),
    });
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
    setConfirm({
      title: t(lang, "clearBookmarksTitle"),
      message: t(lang, "clearBookmarksMsg"),
      confirmLabel: t(lang, "confirmDelete"),
      danger: true,
      action: () =>
        invoke("delete_bookmarks")
          .then(() => {
            setBookmarks([]);
            notify(t(lang, "bookmarksCleared"));
          })
          .catch((e) => setError(String(e))),
    });
  };

  const removeBookmark = (i: number) => {
    return invoke("delete_bookmark", { index: i })
      .then(() => invoke<Bookmark[]>("get_bookmarks").then(setBookmarks))
      .then(() => notify(t(lang, "bookmarkRemoved")))
      .catch((e) => setError(String(e)));
  };

  // Space toggles play/pause/resume; arrows move between ayahs.
  const togglePlayPause = () => {
    if (isPlaying) return transport("pause");
    if (paused) return transport("resume");
    return play();
  };

  // Global keyboard shortcuts (disabled while any dialog/overlay is open, and
  // while the dedicated tap-to-mark screen owns the keyboard).
  useKeyboardShortcuts({
    onToggle: togglePlayPause,
    onNext: nextAyah,
    onPrev: prevAyah,
    onHelp: () => setShowShortcuts((v) => !v),
    enabled:
      !confirm &&
      !showShortcuts &&
      blockedSurah === null &&
      !tapMark &&
      !calib &&
      !timingCalib,
  });

  // Load the waveform for the current ayah (shared by the listen/repeat phases).
  const currentSurah = current?.surah;
  const currentAyah = current?.ayah;
  useEffect(() => {
    if (!currentSurah || !currentAyah) return;
    let cancelled = false;
    invoke<number[]>("waveform", {
      reciterId,
      surah: currentSurah,
      ayah: currentAyah,
      bars: 64,
    })
      .then((w) => {
        if (!cancelled) setWaveform(w);
      })
      .catch(() => {
        if (!cancelled) setWaveform([]);
      });
    return () => {
      cancelled = true;
    };
  }, [currentSurah, currentAyah, reciterId]);

  if (tapMark) {
    const info = surahs.find((s) => s.number === tapMark.surah);
    return (
      <TapMark
        lang={lang}
        reciterId={tapMark.reciterId}
        surah={tapMark.surah}
        ayahCount={info?.ayah_count ?? 1}
        onSaved={onTapSaved}
        onBack={() => setTapMark(null)}
      />
    );
  }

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
      <header>
        <div className="header-row">
          <h1>{t(lang, "title")}</h1>
          <Button variant="ghost" icon ariaLabel={t(lang, "help")} onClick={() => setShowShortcuts(true)}>?</Button>
        </div>
      </header>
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
            onPickZip={pickZip}
            onAddReciter={doAddReciter}
            onScanFolder={doScanFolder}
            scanReport={scanReport}
            needsTiming={needsTiming}
            onStartTapMark={startTapMark}
            importReport={importReport}
            onExportTimings={doExportTimings}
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
            onBackup={() => void doBackup()}
            onRestore={() => void doRestore()}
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
        waveform={waveform}
        range={{ from, to }}
        onPrev={prevAyah}
        onPlay={play}
        onPause={() => transport("pause")}
        onResume={() => transport("resume")}
        onNext={nextAyah}
      />
      {showText && text && <div className="nowtext">{text}</div>}

      <TabBar lang={lang} tab={tab} onChange={setTab} />
      {blockedSurah !== null && (
        <BlockedDialog
          lang={lang}
          surah={blockedSurah}
          onMark={() => {
            startTapMark(blockedSurah);
            setBlockedSurah(null);
          }}
          onForce={() => {
            const count = surahs.find((s) => s.number === blockedSurah)?.ayah_count ?? 1;
            startRange(blockedSurah, 1, count, true);
            setBlockedSurah(null);
          }}
          onCancel={() => setBlockedSurah(null)}
        />
      )}
      {confirm && (
        <ConfirmDialog
          lang={lang}
          title={confirm.title}
          message={confirm.message}
          confirmLabel={confirm.confirmLabel}
          danger={confirm.danger}
          onConfirm={async () => {
            const c = confirm;
            setConfirm(null);
            if (c) await c.action();
          }}
          onCancel={() => setConfirm(null)}
        />
      )}
      {showShortcuts && <ShortcutsDialog lang={lang} onClose={() => setShowShortcuts(false)} />}
      <Toast toast={toast} onClose={() => setToast(null)} />
    </div>
  );
}