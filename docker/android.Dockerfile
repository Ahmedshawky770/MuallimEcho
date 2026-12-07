# Reproducible Android (APK/AAB) build for Muallim Echo.
#
# The host only needs Docker — no JDK, Android SDK/NDK, Rust or Node required.
# The image pins every toolchain so builds are identical in CI and locally.
#
#   docker build -f docker/android.Dockerfile -t muallim-echo-android .
#   docker run --rm -v "$PWD"/dist-android:/out muallim-echo-android
#
# The APK is copied to ./dist-android/ on the host.

# Node 20 (for the Vite frontend) + glibc; JDK/SDK/NDK/Rust added below.
FROM node:20-bookworm-slim

ENV DEBIAN_FRONTEND=noninteractive \
    ANDROID_HOME=/opt/android-sdk \
    JAVA_HOME=/usr/lib/jvm/java-17-openjdk-amd64 \
    PATH=/root/.cargo/bin:/opt/android-sdk/cmdline-tools/latest/bin:/opt/android-sdk/platform-tools:$PATH

# Host tooling + JDK 17 (Node is already provided by the base image).
RUN apt-get update && apt-get install -y --no-install-recommends \
      curl wget unzip git ca-certificates build-essential libssl-dev pkg-config file \
      openjdk-17-jdk \
    && rm -rf /var/lib/apt/lists/*

# Rust + Android targets.
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y \
    && rustup target add aarch64-linux-android armv7-linux-androideabi \
         i686-linux-android x86_64-linux-android

# Android SDK command-line tools + NDK + platform/build-tools.
RUN mkdir -p "$ANDROID_HOME/cmdline-tools" \
    && wget -q https://dl.google.com/android/repository/commandlinetools-linux-11076708_latest.zip -O /tmp/cmdline.zip \
    && unzip -q /tmp/cmdline.zip -d "$ANDROID_HOME/cmdline-tools" \
    && mv "$ANDROID_HOME/cmdline-tools/cmdline-tools" "$ANDROID_HOME/cmdline-tools/latest" \
    && rm /tmp/cmdline.zip \
    && yes | sdkmanager --licenses >/dev/null 2>&1 \
    && sdkmanager "platform-tools" "platforms;android-34" "build-tools;34.0.0" "ndk;26.1.10909125"

WORKDIR /app
COPY . .

# Frontend + generate the Android project + build a debug APK.
# (npx tauri comes from the @tauri-apps/cli devDependency installed by npm ci.)
# Only the arm64 target is built here to keep the image build fast; drop
# `--target aarch64` to build for every ABI.
RUN npm ci \
    && npm run build \
    && npx tauri android init \
    && npx tauri android build --apk --target aarch64

# Copy the produced APK(s) to a mounted /out on `docker run`.
CMD ["bash", "-c", "find src-tauri/gen/android/app/build/outputs -name '*.apk' -exec cp -v {} /out/ \\;"]