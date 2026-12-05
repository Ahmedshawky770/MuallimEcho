import { t, type Lang } from "../i18n";

export type Tab = "home" | "mushaf";

type Props = {
  lang: Lang;
  tab: Tab;
  onChange: (tab: Tab) => void;
};

export default function TabBar({ lang, tab, onChange }: Props) {
  return (
    <nav className="tabbar">
      <button type="button" className={tab === "home" ? "active" : ""} onClick={() => onChange("home")}>
        {t(lang, "home")}
      </button>
      <button type="button" className={tab === "mushaf" ? "active" : ""} onClick={() => onChange("mushaf")}>
        {t(lang, "mushaf")}
      </button>
    </nav>
  );
}