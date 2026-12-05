# 10 — Build & Environment

## Toolchain requirements

| Component | Version / requirement | Source |
|-----------|----------------------|--------|
| Rust | edition 2024, `rust-version = "1.90"` | `Cargo.toml` |
| Node | 22 (CI) | `build.yml` |
| Tauri | 2.x | `Cargo.toml`, `package.json` |
| Frontend | React 19, Vite 8, TypeScript ~7 | `package.json` |

## Prerequisites (Linux)

The repo vendors a pkg-config file and linker flags for ALSA:

`src-tauri/.cargo/config.toml`
```toml
[target.x86_64-unknown-linux-gnu]
rustflags = ["-L", "native=lib"]
[env]
PKG_CONFIG_PATH = { value = "lib/pkgconfig", relative = true }
```

`src-tauri/lib/pkgconfig/alsa.pc` is provided so `rodio`'s ALSA backend can be
located without a system-wide ALSA dev package on the build host.

## Build commands

**Frontend only**
```bash
npm install
npm run build     # tsc -b && vite build  -> dist/
npm run dev       # vite dev server (used by tauri dev)
npm run lint      # biome lint
```

**Rust backend only**
```bash
cd src-tauri
cargo build       # debug build
cargo build --release
```

**Full native app (Tauri)**
```bash
npx tauri build     # bundles all targets
# or
cargo tauri dev     # dev mode (launches Vite + app)
```

> `npx tauri ...` (equivalently `cargo tauri ...`) works because
> `@tauri-apps/cli` is a devDependency; the `tauri` binary is resolved from
> `node_modules/.bin`. There is intentionally **no** `npm run tauri` script.

## What `tauri.conf.json` controls

| Field | Value |
|-------|-------|
| `productName` | `Muallim Echo` |
| `identifier` | `com.muallimecho.desktop` |
| `frontendDist` | `../dist` |
| `devUrl` | `http://localhost:5173` |
| `beforeDevCommand` | `npm run dev` |
| `beforeBuildCommand` | `npm run build` |
| Window | 1100×760, resizable, not fullscreen |
| `bundle.resources` | `resources/quran_uthmani.json` |
| `bundle.targets` | `all` |

### CSP (verbatim)

```
default-src 'self';
img-src 'self' data: https://everyayah.com;
media-src 'self' blob: https://everyayah.com;
connect-src 'self' ipc: http://ipc.localhost https://ipc.localhost https://everyayah.com;
style-src 'self' 'unsafe-inline';
font-src 'self' data:
```

## Build pipeline

```mermaid
flowchart LR
    A[npm run build] --> B["tsc -b (typecheck)<br/>vite build"]
    B --> C["dist/ (html, js, css, fonts)"]
    C --> D["cargo tauri build"]
    E[src-tauri/src] --> D
    F[resources/*] --> D
    D --> G["Native bundles<br/>(deb/appimage/msi/dmg/app)"]
```

## CI (`.github/workflows/build.yml`)

```mermaid
flowchart TD
    T[push to main / manual] --> M["matrix: ubuntu, windows, macos"]
    M --> S1[checkout]
    S1 --> S2[setup-node 22]
    S2 --> S3[dtolnay/rust-toolchain stable]
    S3 --> S3b[install Linux Tauri deps (ubuntu only)]
    S3b --> S4[npm ci]
    S4 --> S5[npm test]
    S5 --> S6[npx tauri build]
```

Builds run on all three desktop OSes on every push to `main` and on manual
dispatch. The Ubuntu job installs the Tauri system libraries
(`libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`,
`libssl-dev`, `build-essential`) before building.

## TypeScript project layout

- `tsconfig.json` — solution file referencing `tsconfig.app.json` (the `src`
  app) and `tsconfig.node.json` (the Vite config).
- Both use `verbatimModuleSyntax`, `noEmit`, strict unused checks, and
  `erasableSyntaxOnly`.
- Linting is **Biome** (`biome.json`); `recommended` rules are on, `noExplicitAny`
  is off. Run via `npm run lint` (invokes `node node_modules/@biomejs/biome/bin/biome lint .`
  so it works on filesystems that cannot create `.bin` symlinks).

## Cargo feature flags

```toml
[features]
default = ["custom-protocol"]
custom-protocol = ["tauri/custom-protocol"]
```

## Dependency hygiene

The manifest was cleaned: `anyhow`, `tracing`, `tracing-subscriber`,
`futures-util`, `bytes`, `url`, `rusqlite`, `sha2`, `hex`, and the unused
`tauri-plugin-shell` / `-fs` / `-opener` plugins were removed. Only
`tauri-plugin-log` and `tauri-plugin-dialog` remain. Remaining dependencies are
all referenced in `src/`.