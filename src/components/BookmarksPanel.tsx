import { t, type Lang } from "../i18n";
import type { Bookmark, CurrentAyah, Surah } from "../types";
import Button from "./Button";

type Props = {
  lang: Lang;
  surahs: Surah[];
  bookmarks: Bookmark[];
  current: CurrentAyah | null;
  note: string;
  onNote: (v: string) => void;
  onAdd: () => void;
  onClear: () => void;
  onRemove: (index: number) => void;
};

export default function BookmarksPanel(props: Props) {
  const { lang, surahs, bookmarks, current, note, onNote, onAdd, onClear, onRemove } = props;
  const nameOf = (surah: number) =>
    surahs.find((s) => s.number === surah)?.name_ar.replace(/^سُورَةُ\s*/, "") ?? surah;
  return (
    <div className="settings">
      <div className="row">
        <input
          type="text"
          placeholder={t(lang, "note")}
          value={note}
          onChange={(e) => onNote(e.target.value)}
        />
        <Button variant="primary" disabled={!current} pendingLabel={t(lang, "saving")} onClick={onAdd}>{t(lang, "addBookmark")}</Button>
        <Button variant="danger" disabled={bookmarks.length === 0} pendingLabel={t(lang, "deleting")} onClick={onClear}>{t(lang, "deleteBookmarks")}</Button>
      </div>
      {bookmarks.length === 0 ? (
        <div className="muted">{t(lang, "noBookmarks")}</div>
      ) : (
        <ul className="bookmarks">
          {bookmarks.map((b, i) => (
            // biome-ignore lint/suspicious/noArrayIndexKey: the same ayah may be bookmarked more than once
            <li key={`${b.surah}:${b.ayah}:${i}`}>
              <Button icon variant="danger" ariaLabel="×" cooldownMs={250} onClick={() => onRemove(i)}>×</Button>
              <span>
                {nameOf(b.surah)} — {t(lang, "ayah")} {b.ayah}
                {b.note ? ` — ${b.note}` : ""}
              </span>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}