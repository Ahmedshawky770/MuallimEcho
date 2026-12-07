import { t, type Lang } from "../i18n";
import { formatBytes } from "../format";
import Button from "./Button";

type Props = {
  lang: Lang;
  onDownloadSurah: () => void;
  onDownloadAll: () => void;
  downloadStatus: string;
  onRefreshStorage: () => void;
  onDeleteAudio: () => void;
  storageBytes: number | null;
  onBackup: () => void;
  onRestore: () => void;
};

export default function DataPanel(props: Props) {
  const {
    lang, onDownloadSurah, onDownloadAll, downloadStatus, onRefreshStorage,
    onDeleteAudio, storageBytes, onBackup, onRestore,
  } = props;
  return (
    <div className="settings">
      <div className="row">
        <Button variant="secondary" pendingLabel={t(lang, "downloading")} onClick={onDownloadSurah}>{t(lang, "download")}</Button>
        <Button variant="secondary" pendingLabel={t(lang, "downloading")} onClick={onDownloadAll}>{t(lang, "downloadAll")}</Button>
      </div>
      {downloadStatus && <div className="muted">{downloadStatus}</div>}

      <h4>{t(lang, "backup")}</h4>
      <div className="row">
        <Button variant="secondary" pendingLabel={t(lang, "backingUp")} onClick={onBackup}>{t(lang, "backup")}</Button>
        <Button variant="secondary" pendingLabel={t(lang, "restoring")} onClick={onRestore}>{t(lang, "restore")}</Button>
      </div>
      <div className="muted">{t(lang, "backupHint")}</div>

      <h4>{t(lang, "storage")}</h4>
      <div className="row">
        <Button variant="secondary" pendingLabel={t(lang, "calculating")} onClick={onRefreshStorage}>{t(lang, "storageSize")}</Button>
        <Button variant="danger" pendingLabel={t(lang, "deleting")} onClick={onDeleteAudio}>{t(lang, "delete")}</Button>
      </div>
      {storageBytes !== null && (
        <div className="muted">{t(lang, "storageSize")}: {formatBytes(storageBytes)}</div>
      )}
    </div>
  );
}