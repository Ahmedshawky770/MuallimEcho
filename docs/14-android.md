# 14 — Android Build

Muallim Echo is a Tauri 2 app, so the same Rust backend + React frontend build
for Android. The Tauri config already targets Android
(`bundle.android` in `src-tauri/tauri.conf.json`, `minSdkVersion` 24).

There are three ways to build/validate, from lightest to heaviest:

| Goal | Command | Needs |
|------|---------|-------|
| Validate config + frontend + backend (no SDK) | `npm run android:check` | Node + Rust only |
| Reproducible APK (pinned toolchain) | `npm run android:build` | Docker only |
| Manual/CI with a local SDK | `npx tauri android build --apk` | JDK 17 + Android SDK/NDK |

## 1. Host-side check (no Android SDK)

`npm run android:check` (→ `scripts/android-check.sh`) validates the
`bundle.android` config, builds the frontend, and `cargo check`s the backend. If
an NDK C toolchain (`aarch64-linux-android-clang`) is on `PATH` it also
compile-checks the Android target; otherwise it skips that step and points you to
the Docker build. This runs in any CI or dev box with just Node + Rust.

## 2. Reproducible Docker build (recommended)

The host needs **only Docker** — JDK, SDK, NDK, Rust and Node are pinned inside
`docker/android.Dockerfile`:

```bash
npm run android:build          # → ./dist-android/*.apk
# or manually:
docker build -f docker/android.Dockerfile -t muallim-echo-android .
docker run --rm -v "$PWD/dist-android:/out" muallim-echo-android
```

## 3. Manual build with a local SDK

### One-time project generation

The native Android project is generated (not committed) under
`src-tauri/gen/android`:

```bash
# Requires the Android SDK + NDK and JDK 17.
npx tauri android init
```

`tauri android init` creates a Gradle project wired to the Rust crate. Commit or
regenerate it per machine; it is typically git-ignored.

## Build an APK / AAB

```bash
# Debug APK (installs on a connected device/emulator).
npx tauri android build --apk

# Release bundle for the Play Store.
npx tauri android build --aab
```

The Rust targets must be installed first:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi \
  i686-linux-android x86_64-linux-android
```

## Notes

- **Offline-first** — the Quran text, fonts, timings and settings are bundled or
  local; no network is required to study. Downloading new recitations is optional.
- **Audio** — playback uses the platform audio device via rodio/cpal; per-ayah
  timing is identical to desktop (the engine is shared).
- **Storage** — reciter audio and `library.json`/`meta.json` live under the app's
  data dir; the full-library backup/restore (`.zip`) works the same on Android for
  moving a library on/off the device.
- **CI** — the `android` job in `.github/workflows/build.yml` installs the SDK +
  NDK, adds the Rust Android targets, runs `tauri android init`, and builds the
  APK on every push.

## Signing

Release builds require a keystore. Configure it in
`src-tauri/gen/android/keystore.properties` (or the CI secrets) — never commit the
keystore or its passwords.