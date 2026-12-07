#!/usr/bin/env bash
# Build a debug Android APK in a reproducible Docker image (JDK + SDK + NDK +
# Rust + Node are all pinned inside). The host only needs Docker.
# Output: ./dist-android/*.apk
set -euo pipefail
cd "$(dirname "$0")/.."

mkdir -p dist-android
echo "==> Building the Android build image (first run downloads SDK/NDK, ~GBs)"
docker build -f docker/android.Dockerfile -t muallim-echo-android .

echo "==> Building the APK inside the image"
docker run --rm -v "$PWD/dist-android:/out" muallim-echo-android

echo "==> Done. APK(s) in ./dist-android"