# 09 — i18n & Fonts

## Internationalization (`src/i18n.ts`)

A minimal, dependency-free string table with two locales (`ar`, `en`) and a
`t()` helper.

```ts
export const strings = { ar: {...}, en: {...} } as const;
export type Lang = keyof typeof strings;            // "ar" | "en"
export function t(lang: Lang, key: keyof strings["ar"]) { return strings[lang][key] ?? key; }
```

### Keys (both locales)

| Key | Arabic | English |
|-----|--------|---------|
| `title` | معلم | Muallim |
| `surah` | سورة | Surah |
| `from` | من | From |
| `to` | إلى | To |
| `play` | تشغيل | Play |
| `pause` | إيقاف مؤقت | Pause |
| `resume` | متابعة | Resume |
| `stop` | إيقاف | Stop |
| `calibrate` | معايرة | Calibrate |
| `showText` | إظهار النص | Show text |
| `basmala` | تشغيل البسملة قبل السورة | Play basmala before surah |
| `extra` | إضافي (ثوانٍ) | Extra (seconds) |
| `repeatAyah` | تكرار الآية | Repeat ayah |
| `gapMultiplier` | معامل الصمت (× الآية) | Gap multiplier (× ayah) |
| `listen` | استمع | Listen |
| `repeat` | رَدِّد | Repeat |
| `finished` | انتهى | Finished |
| `about` | حول | About |

> Some strings are **hardcoded Arabic** in `App.tsx` and not routed through
> `t()` — e.g. the calibration screen title `"معايرة Trim"`, the current-ayah
> line `"سورة {n} آية {m}"`, and the About paragraph. These remain Arabic in
> English mode.

### Direction handling

`App.tsx` keeps `<html lang>` and `<html dir>` in sync with the selected
language:

```ts
document.documentElement.lang = lang;
document.documentElement.dir  = lang === 'ar' ? 'rtl' : 'ltr';
```

`index.html` ships with `lang="ar" dir="rtl"` as the default.

## Fonts

Two font files are **bundled** with the app (not merely referenced):

| Font | File | Used for |
|------|------|----------|
| Amiri | `resources/fonts/Amiri-Regular.ttf` | Quranic text (`.text p`) |
| IBM Plex Sans Arabic | `resources/fonts/IBMPlexSansArabic-Regular.ttf` | UI (`html`) |

- Declared in `App.css` via `@font-face` with `src: url("/fonts/...")`.
- Served from `public/fonts/` in dev and `dist/fonts/` after build.
- Also listed under `bundle.resources` in `tauri.conf.json` so they ship inside
  the native bundle.

Font stacks include fallbacks: `"IBM Plex Sans Arabic", "Cairo", "Tajawal",
sans-serif` for UI and `"Amiri", "Noto Naskh Arabic", serif` for Quran text.

## CSP note

`tauri.conf.json` sets a restrictive Content-Security-Policy. `font-src 'self'
data:` and `style-src 'self' 'unsafe-inline'` are allowed, which is what the
bundled fonts and inline-styled elements require.