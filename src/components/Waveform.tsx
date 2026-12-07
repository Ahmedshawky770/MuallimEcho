type Props = {
  /** Normalized peak amplitudes (0..1), one per bar. */
  values: number[];
  /** Playback progress within the ayah, 0..1. */
  progress: number;
};

/**
 * A compact waveform rendered as vertical bars. The played portion is drawn in
 * the accent colour and the remainder in the muted surface colour. Rendered
 * left-to-right so it reads consistently in both RTL and LTR layouts.
 */
export default function Waveform({ values, progress }: Props) {
  const n = values.length || 1;
  const played = Math.round(Math.min(1, Math.max(0, progress)) * n);
  return (
    <div className="waveform" dir="ltr" aria-hidden="true">
      {values.map((v, i) => (
        <span
          // biome-ignore lint/suspicious/noArrayIndexKey: bar order is the identity
          key={i}
          className={`wave-bar${i < played ? " played" : ""}`}
          style={{ blockSize: `${Math.max(6, Math.round(v * 100))}%` }}
        />
      ))}
    </div>
  );
}