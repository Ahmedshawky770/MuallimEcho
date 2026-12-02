import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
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
  repeat_ayah: number;
  silent_gap_multiplier: number;
  play_basmala: boolean;
};
type TrimResult = { surah: number; ayah: number; speech_start_ms: number; speech_end_ms: number; duration_ms: number };
type AyahEvent = { surah: number; ayah: number; phase: string; listen_ms: number; silence_ms: number };
type DownloadProgress = { surah: number; ayah: number; done: number; total: number; bytes: number };
type Bookmark = { surah: number; ayah: number; note: string };

export default function App() {
  const [surahs, setSurahs] = useState<Surah[]>([]);
  const [surah, setSurah] = useState(1);
  const [from, setFrom] = useState(1);
  const [to, setTo] = useState(7);
  const [settings, setSettings] = useState<Settings | null>(null);
  const [phase, setPhase] = useState("idle");
  const [current, setCurrent] = useState<{ surah: number; ayah: number } | null>(null);
  const [text, setText] = useState("");
  const [showText, setShowText] = useState(true);
  const [lang, setLang] = useState<Lang>("ar");
  const [error, setError] = useState("");

  // downloads / storage
  const [downloadStatus, setDownloadStatus] = useState("");
  const [storageBytes, setStorageBytes] = useState<number | null>(null);

  // bookmarks
  const [bookmarks, setBookmarks] = useState<Bookmark[]>([]);
  const [note, setNote] = useState("");

  // calibration
  const [calib, setCalib] = useState(false);
  const [calibSurah, setCalibSurah] = useState(1);
  const [calibAyah, setCalibAyah] = useState(1);
  const [trim, setTrim] = useState<TrimResult | null>(null);
  const [startMs, setStartMs] = useState(0);
  const [endMs, setEndMs] = useState(0);

  useEffect(() => {
    document.documentElement.lang = lang;
    document.documentElement.dir = lang === "ar" ? "rtl" : "ltr";
  }, [lang]);

  useEffect(() => {
    invoke<Surah[]>("get_surahs").then(setSurahs).catch((e) => setError(String(e)));
    invoke<Settings>("get_settings").then(setSettings).catch((e) => setError(String(e)));
    invoke<Bookmark[]>("get_bookmarks").then(setBookmarks).catch(() => {});
  }, []);

  useEffect(() => {
    const unsubs: Array<() => void> = [];
    listen<AyahEvent>("ayah_start", (e) => {
      setCurrent({ surah: e.payload.surah, ayah: e.payload.ayah });
      setPhase("listen");
      if (showText) {
        invoke<string | null>("get_ayah_text", { surah: e.payload.surah, ayah: e.payload.ayah })
          .then((txt) => setText(txt ?? ""))
          .catch(() => {});
      }
    }).then((u) => unsubs.push(u));
    listen<AyahEvent>("silence_start", (e) => {
      setPhase("repeat");
      if (showText) {
        invoke<string | null>("get_ayah_text", { surah: e.payload.surah, ayah: e.payload.ayah })
          .then((txt) => setText(txt ?? ""))
          .catch(() => {});
      }
    }).then((u) => unsubs.push(u));
    listen("playback_finished", () => setPhase("finished")).then((u) => unsubs.push(u));
    listen<string>("player_error", (e) => setError(e.payload)).then((u) => unsubs.push(u));
    listen<DownloadProgress>("download_progress", (e) => {
      const p = e.payload;
      setDownloadStatus(`${t(lang, "downloading")} ${p.surah}:${p.ayah} (${p.done}/${p.total})`);
    }).then((u) => unsubs.push(u));
    return () => unsubs.forEach((u) => u());
  }, [showText, lang]);

  useEffect(() => {
    if (!calib) return;
    invoke<TrimResult | null>("get_trim", { surah: calibSurah, ayah: calibAyah })
      .then((tr) => {
        setTrim(tr);
        if (tr) {
          setStartMs(tr.speech_start_ms);
          setEndMs(tr.speech_end_ms);
        }
      })
      .catch((e) => setError(String(e)));
  }, [calib, calibSurah, calibAyah]);

  const selectedSurah = surahs.find((s) => s.number === surah);

  const startRange = (s: number, f: number, tt: number) => {
    invoke("play_range", { req: { surah: s, from: f, to: tt, range_repeat: 1, volume: 1.0 } })
      .catch((e) => setError(String(e)));
    setPhase("playing");
  };

  const play = () => startRange(surah, from, to);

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

  const saveTrim = () => {
    invoke("calibrate_trim", {
      surah: calibSurah,
      ayah: calibAyah,
      speechStartMs: startMs,
      speechEndMs: endMs,
    })
      .then(() => setCalib(false))
      .catch((e) => setError(String(e)));
  };

  const doDownloadSurah = () => {
    setDownloadStatus(t(lang, "downloading"));
    invoke("download_surah", { surah })
      .then(() => setDownloadStatus(""))
      .catch((e) => {
        setError(String(e));
        setDownloadStatus("");
      });
  };

  const doDownloadAll = () => {
    setDownloadStatus(t(lang, "downloading"));
    invoke("download_all")
      .then(() => setDownloadStatus(""))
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

  const addBookmark = () => {
    if (!current) return;
    invoke("add_bookmark", { surah: current.surah, ayah: current.ayah, note })
      .then(() => {
        setNote("");
        return invoke<Bookmark[]>("get_bookmarks").then(setBookmarks);
      })
      .catch((e) => setError(String(e)));
  };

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

      <section className="controls">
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
            {surahs.map((s) => (
              <option key={s.number} value={s.number}>{s.number}. {s.name_ar}</option>
            ))}
          </select>
        </label>
        <NumberField label={t(lang, "from")} value={from} min={1} max={selectedSurah?.ayah_count ?? 1} onCommit={setFrom} />
        <NumberField label={t(lang, "to")} value={to} min={1} max={selectedSurah?.ayah_count ?? 1} onCommit={setTo} />
        <button onClick={play}>{t(lang, "play")}</button>
        <button onClick={() => invoke("pause")}>{t(lang, "pause")}</button>
        <button onClick={() => invoke("resume")}>{t(lang, "resume")}</button>
        <button onClick={() => invoke("stop")}>{t(lang, "stop")}</button>
        <button onClick={prevAyah}>{t(lang, "prev")}</button>
        <button onClick={nextAyah}>{t(lang, "next")}</button>
        <button onClick={restartAyah}>{t(lang, "restart")}</button>
        <button onClick={() => setCalib(true)}>{t(lang, "calibrate")}</button>
        <button onClick={() => setLang(lang === "ar" ? "en" : "ar")}>{lang === "ar" ? "EN" : "AR"}</button>
      </section>

      <section className="phase">
        <div className="phase-label">
          {phase === "listen" ? t(lang, "listen") : phase === "repeat" ? t(lang, "repeat") : phase === "finished" ? t(lang, "finished") : phase}
        </div>
        {current && (
          <div className="current">
            {t(lang, "surah")} {current.surah} {t(lang, "ayah")} {current.ayah}
          </div>
        )}
      </section>

      {showText && (
        <section className="text">
          <p>{text}</p>
        </section>
      )}

      <section className="settings">
        <h3>{t(lang, "settings")}</h3>
        <NumberField
          label={t(lang, "extra")}
          value={settings?.extra_seconds ?? 2}
          step={0.5}
          min={0}
          onCommit={(v) => settings && saveSettings({ ...settings, extra_seconds: v })}
        />
        <NumberField
          label={t(lang, "repeatAyah")}
          value={settings?.repeat_ayah ?? 1}
          min={1}
          max={20}
          onCommit={(v) => settings && saveSettings({ ...settings, repeat_ayah: Math.round(v) })}
        />
        <NumberField
          label={t(lang, "gapMultiplier")}
          value={settings?.silent_gap_multiplier ?? 0.5}
          step={0.1}
          min={0}
          max={3}
          onCommit={(v) => settings && saveSettings({ ...settings, silent_gap_multiplier: v })}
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
        <h3>{t(lang, "download")}</h3>
        <div className="row">
          <button onClick={doDownloadSurah}>{t(lang, "download")}</button>
          <button onClick={doDownloadAll}>{t(lang, "downloadAll")}</button>
        </div>
        {downloadStatus && <div className="muted">{downloadStatus}</div>}
      </section>

      <section className="settings">
        <h3>{t(lang, "storage")}</h3>
        <div className="row">
          <button onClick={refreshStorage}>{t(lang, "storageSize")}</button>
          <button onClick={deleteAudio}>{t(lang, "delete")}</button>
        </div>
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
        </div>
        {bookmarks.length === 0 ? (
          <div className="muted">{t(lang, "noBookmarks")}</div>
        ) : (
          <ul className="bookmarks">
            {bookmarks.map((b, i) => (
              <li key={`${b.surah}:${b.ayah}:${i}`}>
                {t(lang, "surah")} {b.surah} {t(lang, "ayah")} {b.ayah}
                {b.note ? ` — ${b.note}` : ""}
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="settings">
        <h3>{t(lang, "about")}</h3>
        <p>{t(lang, "aboutText")}</p>
      </section>
    </div>
  );
}