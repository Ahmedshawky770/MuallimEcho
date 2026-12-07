import { t, type Lang } from "../i18n";
import type { ImportReport, Reciter, ScanReport } from "../types";
import Button from "./Button";

type Props = {
  lang: Lang;
  reciters: Reciter[];
  reciterId: string;
  onReciter: (id: string) => void;
  onDeleteReciter: () => void;
  reciterName: string;
  onReciterName: (v: string) => void;
  onPickFolder: () => void;
  folderPath: string;
  onPickZip: () => void;
  onAddReciter: () => void;
  onScanFolder: () => void;
  scanReport: ScanReport | null;
  needsTiming: number[];
  onStartTapMark: (surah: number) => void;
  importReport: ImportReport | null;
  onExportTimings: () => void;
  onPickFiles: () => void;
  filePaths: string;
  onImportSurahs: () => void;
  importMsg: string;
  onPickTiming: () => void;
};

export default function LibraryPanel(props: Props) {
  const {
    lang, reciters, reciterId, onReciter, onDeleteReciter,
    reciterName, onReciterName, onPickFolder, folderPath, onAddReciter,
    onPickZip, onScanFolder, scanReport, needsTiming, onStartTapMark, importReport, onExportTimings,
    onPickFiles, filePaths, onImportSurahs, importMsg, onPickTiming,
  } = props;
  const canDelete = !reciters.find((r) => r.id === reciterId && (r.builtin || r.preset));
  return (
    <div className="settings">
      <select value={reciterId} onChange={(e) => onReciter(e.target.value)}>
        {reciters.length === 0 && <option value="">{t(lang, "noReciters")}</option>}
        {reciters.map((r) => (
          <option key={r.id} value={r.id}>{r.name}</option>
        ))}
      </select>
      <Button variant="danger" disabled={!canDelete} pendingLabel={t(lang, "deleting")} onClick={onDeleteReciter}>{t(lang, "deleteReciter")}</Button>

      <h4>{t(lang, "addReciter")}</h4>
      <input
        type="text"
        placeholder={t(lang, "reciterName")}
        value={reciterName}
        onChange={(e) => onReciterName(e.target.value)}
      />
      <div className="row">
        <Button variant="secondary" pendingLabel={t(lang, "choosing")} onClick={onPickFolder}>{t(lang, "folderPath")}</Button>
        <Button variant="secondary" pendingLabel={t(lang, "importing")} onClick={onAddReciter}>{t(lang, "import")}</Button>
      </div>
      {folderPath && <div className="muted">{folderPath}</div>}

      <div className="row">
        <Button variant="secondary" pendingLabel={t(lang, "choosing")} onClick={onPickZip}>{t(lang, "zipPack")}</Button>
      </div>
      <div className="muted">{t(lang, "zipHint")}</div>

      <h4>{t(lang, "addSurahs")}</h4>
      <div className="row">
        <Button variant="secondary" pendingLabel={t(lang, "choosing")} onClick={onPickFiles}>{t(lang, "filePaths")}</Button>
        <Button variant="secondary" pendingLabel={t(lang, "importing")} onClick={onImportSurahs}>{t(lang, "import")}</Button>
      </div>
      {filePaths && <div className="muted">{filePaths}</div>}
      {importMsg && <div className="muted">{importMsg}</div>}

      <h4>{t(lang, "importTiming")}</h4>
      <div className="row">
        <Button variant="secondary" pendingLabel={t(lang, "importing")} onClick={onPickTiming}>{t(lang, "importTiming")}</Button>
      </div>

      <h4>{t(lang, "scanReport")}</h4>
      <div className="row">
        <Button variant="secondary" pendingLabel={t(lang, "choosing")} onClick={onScanFolder}>{t(lang, "scanFolder")}</Button>
      </div>
      {scanReport ? (
        <div className="muted">
          <div>
            {t(lang, "perAyah")}: {scanReport.per_ayah.length} · {t(lang, "wholeWithTiming")}: {scanReport.whole_with_timing.length} · {t(lang, "needsTiming")}: {scanReport.whole_needs_timing.length} · {t(lang, "rejected")}: {scanReport.rejected.length}
          </div>
          {scanReport.whole_needs_timing.map((s) => (
            <div key={`n${s.surah}`}>
              {t(lang, "needsTiming")}: {s.surah} — {s.file}
            </div>
          ))}
          {scanReport.per_ayah.filter((s) => s.missing_ayahs.length > 0).map((s) => (
            <div key={`m${s.surah}`}>
              {s.surah}: {t(lang, "missingAyahs")} [{s.missing_ayahs.join(", ")}]
            </div>
          ))}
          {scanReport.rejected.map((r) => (
            <div key={`r${r.name}:${r.reason}`}>
              {t(lang, "rejected")}: {r.name} — {r.reason}
            </div>
          ))}
        </div>
      ) : (
        <div className="muted">{t(lang, "noScan")}</div>
      )}

      {needsTiming.length > 0 && (
        <>
          <h4>{t(lang, "markSurahs")}</h4>
          <div className="row">
            {needsTiming.map((s) => (
              <Button key={s} variant="secondary" onClick={() => onStartTapMark(s)}>{s} — {t(lang, "tapMark")}</Button>
            ))}
          </div>
        </>
      )}

      <div className="row">
        <Button variant="secondary" onClick={onExportTimings}>{t(lang, "exportTimings")}</Button>
      </div>
      {importReport && (
        <div className="muted">
          <div>{t(lang, "reportTitle")}: {importReport.name}</div>
          <div>{t(lang, "completed")}: {importReport.completed.length} · {t(lang, "needsTiming")}: {importReport.needs_timing.length}</div>
          {importReport.missing_ayahs.map(([s, m]) => (
            <div key={`ir${s}`}>{s}: {t(lang, "missingAyahs")} [{m.join(", ")}]</div>
          ))}
        </div>
      )}
    </div>
  );
}