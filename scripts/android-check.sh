#!/usr/bin/env bash
# Host-side Android validation that needs NO Android SDK/NDK, JDK or display.
# It proves the Android configuration is valid, the frontend builds, and the Rust
# backend compiles. If an NDK C toolchain is present it also compile-checks the
# Android target; otherwise a full APK is produced via scripts/android-build.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

echo "==> Validating tauri.conf.json android config"
node -e "const c=require('./src-tauri/tauri.conf.json');const a=c.bundle&&c.bundle.android;if(!a)throw new Error('missing bundle.android');if(typeof a.minSdkVersion!=='number')throw new Error('minSdkVersion must be a number');console.log('  android config OK:',JSON.stringify(a));"

echo "==> Building frontend"
npm run build

echo "==> Rust backend compiles (host target)"
# Run from src-tauri/ so its .cargo/config.toml (alsa pkg-config path) applies.
( cd src-tauri && cargo check )

if command -v aarch64-linux-android-clang >/dev/null 2>&1; then
  echo "==> NDK present: compile-checking the Android target"
  rustup target add aarch64-linux-android >/dev/null 2>&1 || true
  ( cd src-tauri && cargo check --target aarch64-linux-android )
else
  echo "==> NDK not found: skipping Android-target compile."
  echo "    For a full APK use: scripts/android-build.sh (Docker) or the CI android job."
fi

echo "All host-side Android checks passed."