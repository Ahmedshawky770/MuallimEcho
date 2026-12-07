/**
 * A minimal end-to-end smoke test for Muallim Echo.
 *
 * It verifies that the webview boots, the app shell renders, and a basic UI
 * interaction (opening the keyboard-shortcuts overlay) works. Audio playback is
 * intentionally not exercised here — that is covered by the Rust unit tests and
 * manual QA — so the suite stays fast and deterministic in CI.
 */
describe("Muallim Echo", () => {
  it("shows the app title", async () => {
    const title = await $("h1");
    await expect(title).toHaveText("معلم");
  });

  it("opens the keyboard-shortcuts overlay from the header help button", async () => {
    await $('[aria-label="مساعدة"]').click();
    const dialog = await $('[role="dialog"]');
    await expect(dialog).toBeDisplayed();
    await expect(dialog).toHaveText(/اختصارات لوحة المفاتيح/);
  });
});