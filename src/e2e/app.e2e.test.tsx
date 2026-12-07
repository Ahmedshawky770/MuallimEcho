import { beforeEach, describe, expect, it, vi } from "vitest";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";

/**
 * Headless, app-level end-to-end test.
 *
 * Unlike the tauri-driver suite (docs/13) this needs no display, webview, audio
 * device or Android SDK: it mounts the real `<App/>` in jsdom and drives it
 * through the *actual* IPC surface, with the Tauri bridge mocked at the module
 * boundary. It therefore runs in `npm test` and in CI on any platform, and
 * catches regressions in the wiring between UI, commands and events.
 */

const { invokeMock, handlers } = vi.hoisted(() => {
  const handlers: Record<string, (e: { payload: unknown }) => void> = {};
  const fixtures: Record<string, unknown> = {
    get_surahs: [
      { number: 1, name_ar: "سُورَةُ ٱلْفَاتِحَةِ", ayah_count: 7, revelation: "Meccan" },
      { number: 2, name_ar: "سُورَةُ ٱلْبَقَرَةِ", ayah_count: 286, revelation: "Medinan" },
    ],
    get_settings: {
      extra_seconds: 0,
      extra_mode_percent: false,
      extra_percent: 0.3,
      extra_min_floor: 1,
      silent_gap_multiplier: 1,
      play_basmala: true,
    },
    get_bookmarks: [],
    get_reciters: [{ id: "husary", name: "محمود خليل", builtin: true, preset: true }],
    get_downloaded_surahs: [1],
    needs_timing_surahs: [],
    import_report: {
      reciter_id: "husary",
      name: "محمود خليل",
      completed: [1],
      needs_timing: [],
      missing_ayahs: [],
    },
    get_surah_ayahs: [
      { ayah: 1, text: "بِسْمِ ٱللَّهِ ٱلرَّحْمَٰنِ ٱلرَّحِيمِ" },
      { ayah: 2, text: "ٱلْحَمْدُ لِلَّهِ رَبِّ ٱلْعَالَمِينَ" },
    ],
    storage_size: 2048,
    waveform: [0.2, 0.5, 0.9, 1, 0.4],
    get_trim: null,
    get_timing: null,
    delete_audio: null,
    delete_bookmarks: null,
    export_library: null,
    import_library: null,
  };
  const invokeMock = vi.fn(async (cmd: string) => fixtures[cmd] ?? null);
  return { invokeMock, handlers };
});

vi.mock("@tauri-apps/api/core", () => ({ invoke: invokeMock }));
vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn((ev: string, cb: (e: { payload: unknown }) => void) => {
    handlers[ev] = cb;
    return Promise.resolve(() => {});
  }),
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({
  open: vi.fn(async () => null),
  save: vi.fn(async () => "/tmp/backup.zip"),
}));

import App from "../App";

beforeEach(() => {
  invokeMock.mockClear();
  for (const k of Object.keys(handlers)) delete handlers[k];
});

describe("App (end-to-end, headless)", () => {
  it("boots and shows the title and the selected reciter", async () => {
    render(<App />);
    expect(await screen.findByText("معلم")).toBeInTheDocument();
    await waitFor(() => expect(invokeMock).toHaveBeenCalledWith("get_reciters"));
  });

  it("opens the keyboard-shortcuts overlay from the header help button", async () => {
    render(<App />);
    fireEvent.click(await screen.findByLabelText("مساعدة"));
    expect(await screen.findByText("اختصارات لوحة المفاتيح")).toBeInTheDocument();
  });

  it("uses the styled confirm dialog (not window.confirm) for deleting audio", async () => {
    render(<App />);
    fireEvent.click(await screen.findByText("حذف الصوتيات"));
    expect(await screen.findByText("حذف كل الصوتيات؟")).toBeInTheDocument();
    // Confirming runs the real command.
    fireEvent.click(screen.getByRole("button", { name: "حذف" }));
    await waitFor(() => expect(invokeMock).toHaveBeenCalledWith("delete_audio"));
  });

  it("switches to the mushaf tab and loads the surah ayahs", async () => {
    render(<App />);
    fireEvent.click(await screen.findByText("المصحف"));
    expect(await screen.findByText("ٱلْحَمْدُ لِلَّهِ رَبِّ ٱلْعَالَمِينَ")).toBeInTheDocument();
    await waitFor(() => expect(invokeMock).toHaveBeenCalledWith("get_surah_ayahs", { surah: 1 }));
  });

  it("offers a full-library backup action", async () => {
    render(<App />);
    // The label appears as both a section heading and a button.
    expect((await screen.findAllByText("نسخة احتياطية")).length).toBeGreaterThan(0);
    expect(screen.getByText("استعادة")).toBeInTheDocument();
  });
});