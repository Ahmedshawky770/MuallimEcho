export type Surah = {
  number: number;
  name_ar: string;
  ayah_count: number;
  revelation: string;
};

export type Settings = {
  extra_seconds: number;
  extra_mode_percent: boolean;
  extra_percent: number;
  extra_min_floor: number;
  silent_gap_multiplier: number;
  play_basmala: boolean;
};

export type TrimResult = {
  surah: number;
  ayah: number;
  speech_start_ms: number;
  speech_end_ms: number;
  duration_ms: number;
};

export type AyahEvent = {
  surah: number;
  ayah: number;
  phase: string;
  listen_ms: number;
  silence_ms: number;
};

export type PreparingEvent = {
  surah: number;
  ayah: number;
  prepared: number;
  total: number;
};

export type DownloadProgress = {
  surah: number;
  ayah: number;
  done: number;
  total: number;
  bytes: number;
};

export type Bookmark = {
  surah: number;
  ayah: number;
  note: string;
};

export type Reciter = {
  id: string;
  name: string;
  builtin: boolean;
  preset?: boolean;
};

export type ImportResult = {
  reciter_id: string;
  imported: number;
  skipped: number;
};

export type ImportDone = {
  kind: "add" | "import";
  reciter_id: string;
  imported: number;
  skipped: number;
};

export type AyahTiming = {
  ayah: number;
  start_ms: number;
  end_ms: number;
};

export type Timing = {
  surah: number;
  ayahs: AyahTiming[];
};

export type AyahText = {
  ayah: number;
  text: string;
};

export type CurrentAyah = {
  surah: number;
  ayah: number;
};

export type Phase = "idle" | "preparing" | "listen" | "repeat" | "finished";