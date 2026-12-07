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

export type RejectedFile = { name: string; reason: string };

export type SurahScan = {
  surah: number;
  kind: "per_ayah" | "whole_with_timing" | "whole_needs_timing";
  file: string;
  expected_ayahs: number;
  present_ayahs: number;
  missing_ayahs: number[];
};

export type ScanReport = {
  total_files: number;
  per_ayah: SurahScan[];
  whole_with_timing: SurahScan[];
  whole_needs_timing: SurahScan[];
  rejected: RejectedFile[];
};

export type WholeTick = { ms: number; total_ms: number };

export type BlockedEvent = { surah: number; reciter_id: string };

export type LibraryDone = {
  kind: "export" | "import";
  reciters: number;
  surahs: number;
  with_timing: number;
  bytes: number;
};

export type TimingExport = {
  surah: number;
  method: string;
  ayahs: { ayah: number; start_ms: number; end_ms: number }[];
};

export type ImportReport = {
  reciter_id: string;
  name: string;
  completed: number[];
  needs_timing: number[];
  missing_ayahs: [number, number[]][];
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