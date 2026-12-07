import { t, type Lang } from "../i18n";
import type { Bookmark, CurrentAyah, ImportReport, Reciter, ScanReport, Settings, Surah } from "../types";
import ControlsPanel from "./ControlsPanel";
import SettingsPanel from "./SettingsPanel";
import LibraryPanel from "./LibraryPanel";
import DataPanel from "./DataPanel";
import BookmarksPanel from "./BookmarksPanel";
import Disclosure from "./Disclosure";

type Props = {
  lang: Lang;
  onToggleLang: () => void;

  surahs: Surah[];
  surah: number;
  onSelectSurah: (n: number) => void;
  surahSearch: string;
  onSearch: (q: string) => void;
  downloaded: number[];
  selectedSurah?: Surah;

  from: number;
  onFrom: (v: number) => void;
  to: number;
  onTo: (v: number) => void;
  onPlay: () => void;
  onRestartAyah: () => void;

  settings: Settings | null;
  onSaveSettings: (s: Settings) => void;
  rangeRepeat: number;
  onRangeRepeat: (v: number) => void;
  volume: number;
  onVolume: (v: number) => void;
  showText: boolean;
  onShowText: (v: boolean) => void;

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

  onDownloadSurah: () => void;
  onDownloadAll: () => void;
  downloadStatus: string;
  onRefreshStorage: () => void;
  onDeleteAudio: () => void;
  storageBytes: number | null;
  onBackup: () => void;
  onRestore: () => void;

  bookmarks: Bookmark[];
  current: CurrentAyah | null;
  note: string;
  onNote: (v: string) => void;
  onAddBookmark: () => void;
  onClearBookmarks: () => void;
  onRemoveBookmark: (i: number) => void;

  onCalibrate: () => void;
  onTimingCalib: () => void;
};

export default function HomeView(props: Props) {
  const { lang, onToggleLang, surahs, surah, onSelectSurah, selectedSurah } = props;
  return (
    <>
      <ControlsPanel
        lang={lang}
        surahSearch={props.surahSearch}
        onSearch={props.onSearch}
        surah={surah}
        onSelectSurah={onSelectSurah}
        surahs={surahs}
        downloaded={props.downloaded}
        from={props.from}
        onFrom={props.onFrom}
        to={props.to}
        onTo={props.onTo}
        selectedSurah={selectedSurah}
        onPlay={props.onPlay}
        onRestartAyah={props.onRestartAyah}
        onCalibrate={props.onCalibrate}
        onTimingCalib={props.onTimingCalib}
        onToggleLang={onToggleLang}
      />

      <Disclosure title={t(lang, "settings")}>
        <SettingsPanel
          lang={lang}
          settings={props.settings}
          onSave={props.onSaveSettings}
          rangeRepeat={props.rangeRepeat}
          onRangeRepeat={props.onRangeRepeat}
          volume={props.volume}
          onVolume={props.onVolume}
          showText={props.showText}
          onShowText={props.onShowText}
        />
      </Disclosure>

      <Disclosure title={t(lang, "library")}>
        <LibraryPanel
          lang={lang}
          reciters={props.reciters}
          reciterId={props.reciterId}
          onReciter={props.onReciter}
          onDeleteReciter={props.onDeleteReciter}
          reciterName={props.reciterName}
          onReciterName={props.onReciterName}
          onPickFolder={props.onPickFolder}
          folderPath={props.folderPath}
          onPickZip={props.onPickZip}
          onAddReciter={props.onAddReciter}
          onScanFolder={props.onScanFolder}
          scanReport={props.scanReport}
          needsTiming={props.needsTiming}
          onStartTapMark={props.onStartTapMark}
          importReport={props.importReport}
          onExportTimings={props.onExportTimings}
          onPickFiles={props.onPickFiles}
          filePaths={props.filePaths}
          onImportSurahs={props.onImportSurahs}
          importMsg={props.importMsg}
          onPickTiming={props.onPickTiming}
        />
      </Disclosure>

      <Disclosure title={t(lang, "download")}>
        <DataPanel
          lang={lang}
          onDownloadSurah={props.onDownloadSurah}
          onDownloadAll={props.onDownloadAll}
          downloadStatus={props.downloadStatus}
          onRefreshStorage={props.onRefreshStorage}
          onDeleteAudio={props.onDeleteAudio}
          storageBytes={props.storageBytes}
          onBackup={props.onBackup}
          onRestore={props.onRestore}
        />
      </Disclosure>

      <Disclosure title={t(lang, "bookmarks")}>
        <BookmarksPanel
          lang={lang}
          surahs={surahs}
          bookmarks={props.bookmarks}
          current={props.current}
          note={props.note}
          onNote={props.onNote}
          onAdd={props.onAddBookmark}
          onClear={props.onClearBookmarks}
          onRemove={props.onRemoveBookmark}
        />
      </Disclosure>

      <Disclosure title={t(lang, "about")}>
        <div className="settings">
          <p className="muted">{t(lang, "aboutText")}</p>
        </div>
      </Disclosure>
    </>
  );
}