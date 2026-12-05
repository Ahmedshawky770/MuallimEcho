import { t, type Lang } from "../i18n";
import type { Reciter } from "../types";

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
  onAddReciter: () => void;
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
    onPickFiles, filePaths, onImportSurahs, importMsg, onPickTiming,
  } = props;
  const canDelete = !reciters.find((r) => r.id === reciterId && (r.builtin || r.preset));
  return (
    <>
      <section className="settings">
        <h3>{t(lang, "library")}</h3>
        <select value={reciterId} onChange={(e) => onReciter(e.target.value)}>
          {reciters.length === 0 && <option value="">{t(lang, "noReciters")}</option>}
          {reciters.map((r) => (
            <option key={r.id} value={r.id}>{r.name}</option>
          ))}
        </select>
        <button onClick={onDeleteReciter} disabled={!canDelete}>{t(lang, "deleteReciter")}</button>
      </section>

      <section className="settings">
        <h3>{t(lang, "addReciter")}</h3>
        <input
          type="text"
          placeholder={t(lang, "reciterName")}
          value={reciterName}
          onChange={(e) => onReciterName(e.target.value)}
        />
        <button onClick={onPickFolder}>{t(lang, "folderPath")}</button>
        {folderPath && <div className="muted">{folderPath}</div>}
        <button onClick={onAddReciter}>{t(lang, "import")}</button>
      </section>

      <section className="settings">
        <h3>{t(lang, "addSurahs")}</h3>
        <button onClick={onPickFiles}>{t(lang, "filePaths")}</button>
        {filePaths && <div className="muted">{filePaths}</div>}
        <button onClick={onImportSurahs}>{t(lang, "import")}</button>
        {importMsg && <div className="muted">{importMsg}</div>}
      </section>

      <section className="settings">
        <h3>{t(lang, "importTiming")}</h3>
        <button onClick={onPickTiming}>{t(lang, "importTiming")}</button>
      </section>
    </>
  );
}