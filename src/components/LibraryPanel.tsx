import { t, type Lang } from "../i18n";
import type { Reciter } from "../types";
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
    </div>
  );
}