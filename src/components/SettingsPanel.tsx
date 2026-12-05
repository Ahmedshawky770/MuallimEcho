import { t, type Lang } from "../i18n";
import type { Settings } from "../types";
import NumberField from "../NumberField";

type Props = {
  lang: Lang;
  settings: Settings | null;
  onSave: (next: Settings) => void;
  rangeRepeat: number;
  onRangeRepeat: (v: number) => void;
  volume: number;
  onVolume: (v: number) => void;
  showText: boolean;
  onShowText: (v: boolean) => void;
};

export default function SettingsPanel(props: Props) {
  const { lang, settings, onSave, rangeRepeat, onRangeRepeat, volume, onVolume, showText, onShowText } = props;
  const patch = (p: Partial<Settings>) => settings && onSave({ ...settings, ...p });
  return (
    <section className="settings">
      <h3>{t(lang, "settings")}</h3>
      <NumberField
        label={t(lang, "extra")}
        value={settings?.extra_seconds ?? 0}
        step={0.5}
        min={0}
        onCommit={(v) => patch({ extra_seconds: v })}
      />
      <label>
        <input
          type="checkbox"
          checked={settings?.extra_mode_percent ?? false}
          onChange={(e) => patch({ extra_mode_percent: e.target.checked })}
        />
        {t(lang, "extraPercentMode")}
      </label>
      {(settings?.extra_mode_percent ?? false) && (
        <>
          <NumberField
            label={t(lang, "extraPercent")}
            value={settings?.extra_percent ?? 0.3}
            step={0.05}
            min={0}
            onCommit={(v) => patch({ extra_percent: v })}
          />
          <NumberField
            label={t(lang, "extraMinFloor")}
            value={settings?.extra_min_floor ?? 1}
            step={0.5}
            min={0}
            onCommit={(v) => patch({ extra_min_floor: v })}
          />
        </>
      )}
      <NumberField
        label={t(lang, "gapMultiplier")}
        value={settings?.silent_gap_multiplier ?? 1}
        step={0.1}
        min={0}
        max={3}
        onCommit={(v) => patch({ silent_gap_multiplier: v })}
      />
      <NumberField
        label={t(lang, "repeatCount")}
        value={rangeRepeat}
        step={1}
        min={0}
        max={100}
        onCommit={onRangeRepeat}
      />
      <NumberField
        label={t(lang, "volume")}
        value={volume}
        step={0.1}
        min={0}
        max={1}
        onCommit={onVolume}
      />
      <label>
        <input
          type="checkbox"
          checked={settings?.play_basmala ?? true}
          onChange={(e) => patch({ play_basmala: e.target.checked })}
        />
        {t(lang, "basmala")}
      </label>
      <label>
        <input type="checkbox" checked={showText} onChange={(e) => onShowText(e.target.checked)} />
        {t(lang, "showText")}
      </label>
    </section>
  );
}