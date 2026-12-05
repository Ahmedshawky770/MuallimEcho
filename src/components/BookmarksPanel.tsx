import { t, type Lang } from "../i18n";
import type { Bookmark, CurrentAyah, Surah } from "../types";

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
    <section className="settings">
      <h3>{t(lang, "bookmarks")}</h3>
      <div className="row">
        <input
          type="text"
          placeholder={t(lang, "note")}
          value={note}
          onChange={(e) => onNote(e.target.value)}
        />
        <button onClick={onAdd} disabled={!current}>{t(lang, "addBookmark")}</button>
        <button onClick={onClear} disabled={bookmarks.length === 0}>{t(lang, "deleteBookmarks")}</button>
      </div>
      {bookmarks.length === 0 ? (
        <div className="muted">{t(lang, "noBookmarks")}</div>
      ) : (
        <ul className="bookmarks">
          {bookmarks.map((b, i) => (
            <li key={`${b.surah}:${b.ayah}:${i}`}>
              <button className="bm-del" aria-label="×" onClick={() => onRemove(i)}>×</button>
              <span>
                {nameOf(b.surah)} — {t(lang, "ayah")} {b.ayah}
                {b.note ? ` — ${b.note}` : ""}
              </span>
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}