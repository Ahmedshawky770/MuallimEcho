import type { Options } from "@wdio/types";

/**
 * WebdriverIO config for Tauri end-to-end tests.
 *
 * Prerequisites (see docs/13-e2e.md):
 *   1. Build the app binary:  `npm run build && (cd src-tauri && cargo build)`
 *   2. Install the driver:    `cargo install tauri-driver`
 *   3. Run the driver:        `tauri-driver`   (serves WebDriver on :4444)
 *   4. Run the suite:         `npm run e2e`
 *
 * On a headless Linux CI, wrap steps 3–4 in `xvfb-run`.
 */
export const config: Options.Testrunner = {
  runner: "local",
  port: 4444,
  specs: ["./e2e/**/*.e2e.ts"],
  maxInstances: 1,
  capabilities: [
    {
      maxInstances: 1,
      "tauri:options": {
        // Path to the built binary, relative to the repo root (where wdio runs).
        application: "src-tauri/target/debug/muallim-echo",
      },
    },
  ],
  logLevel: "warn",
  framework: "mocha",
  reporters: ["spec"],
  mochaOpts: {
    ui: "bdd",
    timeout: 60_000,
  },
};