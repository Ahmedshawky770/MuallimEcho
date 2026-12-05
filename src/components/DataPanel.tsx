import { t, type Lang } from "../i18n";
import { formatBytes } from "../format";

type Props = {
  lang: Lang;
  onDownloadSurah: () => void;
  onDownloadAll: () => void;
  downloadStatus: string;
  onRefreshStorage: () => void;
  onDeleteAudio: () => void;
  storageBytes: number | null;
};

export default function DataPanel(props: Props) {
  const { lang, onDownloadSurah, onDownloadAll, downloadStatus, onRefreshStorage, onDeleteAudio, storageBytes } = props;
  return (
    <>
      <section className="settings">
        <h3>{t(lang, "download")}</h3>
        <button onClick={onDownloadSurah}>{t(lang, "download")}</button>
        <button onClick={onDownloadAll}>{t(lang, "downloadAll")}</button>
        {downloadStatus && <div className="muted">{downloadStatus}</div>}
      </section>

      <section className="settings">
        <h3>{t(lang, "storage")}</h3>
        <button onClick={onRefreshStorage}>{t(lang, "storageSize")}</button>
        <button onClick={onDeleteAudio}>{t(lang, "delete")}</button>
        {storageBytes !== null && (
          <div className="muted">{t(lang, "storageSize")}: {formatBytes(storageBytes)}</div>
        )}
      </section>
    </>
  );
}