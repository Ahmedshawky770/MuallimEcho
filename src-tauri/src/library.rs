//! Reciter library: registry of reciters and import of local audio.
//!
//! Audio is stored per reciter under `audio/<reciter_id>/<SSS>/<AAA>.mp3`
//! (the builtin reciter keeps the legacy `audio/<SSS>/<AAA>.mp3` layout so
//! previously downloaded files keep working). Imported files use the
//! everyayah-style name `SSSSSAAAA.mp3` (e.g. `002255.mp3`).

use crate::error::{AppError, AppResult};
use crate::quran_data;
use crate::storage;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const BUILTIN_ID: &str = "husary";
pub const BUILTIN_NAME: &str = "محمود خليل";
pub const BUILTIN_FOLDER: &str = "Husary_Muallim_128kbps";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Reciter {
    pub id: String,
    pub name: String,
    pub builtin: bool,
    /// True for the built-in everyayah presets (not user-imported, not deletable).
    #[serde(default)]
    pub preset: bool,
    /// everyayah source folder for per-ayah downloads (None for local imports).
    #[serde(default)]
    pub folder: Option<String>,
}

/// Ready-made reciters sourced from everyayah (per-ayah files, no model needed).
/// `(id, display name, everyayah folder)`. Ids are unique. All folders verified.
pub const PRESETS: &[(&str, &str, &str)] = &[
    ("husary", "محمود خليل (معلم)", "Husary_Muallim_128kbps"),
    ("Husary_128kbps", "محمود خليل", "Husary_128kbps"),
    (
        "Husary_128kbps_Mujawwad",
        "محمود خليل (مجود)",
        "Husary_128kbps_Mujawwad",
    ),
    (
        "Minshawy_Teacher_128kbps",
        "المنشاوي (معلم)",
        "Minshawy_Teacher_128kbps",
    ),
    (
        "Minshawy_Murattal_128kbps",
        "المنشاوي (مرتل)",
        "Minshawy_Murattal_128kbps",
    ),
    (
        "Minshawy_Mujawwad_192kbps",
        "المنشاوي (مجود)",
        "Minshawy_Mujawwad_192kbps",
    ),
    (
        "Abdul_Basit_Mujawwad_128kbps",
        "عبد الباسط (مجود)",
        "Abdul_Basit_Mujawwad_128kbps",
    ),
    (
        "Abdul_Basit_Murattal_192kbps",
        "عبد الباسط (مرتل)",
        "Abdul_Basit_Murattal_192kbps",
    ),
    ("Alafasy_128kbps", "مشاري العفاسي", "Alafasy_128kbps"),
    (
        "Abdurrahmaan_As-Sudais_192kbps",
        "عبد الرحمن السديس",
        "Abdurrahmaan_As-Sudais_192kbps",
    ),
    (
        "Abu_Bakr_Ash-Shaatree_128kbps",
        "أبو بكر الشاطري",
        "Abu_Bakr_Ash-Shaatree_128kbps",
    ),
    ("Hudhaify_128kbps", "علي الحذيفي", "Hudhaify_128kbps"),
    (
        "MaherAlMuaiqly128kbps",
        "ماهر المعيقلي",
        "MaherAlMuaiqly128kbps",
    ),
    ("Ghamadi_40kbps", "سعد الغامدي", "Ghamadi_40kbps"),
    ("Ahmed_Neana_128kbps", "أحمد نعينع", "Ahmed_Neana_128kbps"),
    (
        "Yasser_Ad-Dussary_128kbps",
        "ياسر الدوسري",
        "Yasser_Ad-Dussary_128kbps",
    ),
    (
        "Hani_Rifai_192kbps",
        "عبد الهادي رفاعي",
        "Hani_Rifai_192kbps",
    ),
    (
        "Nasser_Alqatami_128kbps",
        "ناصر القطامي",
        "Nasser_Alqatami_128kbps",
    ),
    (
        "Muhammad_Ayyoub_128kbps",
        "محمد أيوب",
        "Muhammad_Ayyoub_128kbps",
    ),
    (
        "Muhammad_Jibreel_128kbps",
        "محمد جبريل",
        "Muhammad_Jibreel_128kbps",
    ),
    (
        "Abdullah_Basfar_192kbps",
        "عبد الله باسفر",
        "Abdullah_Basfar_192kbps",
    ),
    ("Ali_Jaber_64kbps", "علي جابر", "Ali_Jaber_64kbps"),
    ("Fares_Abbad_64kbps", "فارس عباد", "Fares_Abbad_64kbps"),
    (
        "Ibrahim_Akhdar_32kbps",
        "إبراهيم الأخضر",
        "Ibrahim_Akhdar_32kbps",
    ),
    ("Sahl_Yassin_128kbps", "سهل ياسين", "Sahl_Yassin_128kbps"),
    (
        "Salaah_AbdulRahman_Bukhatir_128kbps",
        "صلاح عبد الرحمن بوخاطر",
        "Salaah_AbdulRahman_Bukhatir_128kbps",
    ),
    (
        "Salah_Al_Budair_128kbps",
        "صلاح البدير",
        "Salah_Al_Budair_128kbps",
    ),
    (
        "Saood_ash-Shuraym_128kbps",
        "سعود الشريم",
        "Saood_ash-Shuraym_128kbps",
    ),
    (
        "Yaser_Salamah_128kbps",
        "ياسر سلامة",
        "Yaser_Salamah_128kbps",
    ),
    (
        "Mohammad_al_Tablaway_128kbps",
        "محمد الطبلواي",
        "Mohammad_al_Tablaway_128kbps",
    ),
    (
        "Muhammad_AbdulKareem_128kbps",
        "محمد عبد الكريم",
        "Muhammad_AbdulKareem_128kbps",
    ),
    (
        "Akram_AlAlaqimy_128kbps",
        "أكرم العلقمي",
        "Akram_AlAlaqimy_128kbps",
    ),
    (
        "Ali_Hajjaj_AlSuesy_128kbps",
        "علي حجاج السويسي",
        "Ali_Hajjaj_AlSuesy_128kbps",
    ),
    ("aziz_alili_128kbps", "عزيز عليلي", "aziz_alili_128kbps"),
    (
        "Khaalid_Abdullaah_al-Qahtaanee_192kbps",
        "خالد عبد الله القحطاني",
        "Khaalid_Abdullaah_al-Qahtaanee_192kbps",
    ),
    (
        "Abdullah_Matroud_128kbps",
        "عبد الله مطرود",
        "Abdullah_Matroud_128kbps",
    ),
    (
        "Abdullaah_3awwaad_Al-Juhaynee_128kbps",
        "عبد الله عواد الجهني",
        "Abdullaah_3awwaad_Al-Juhaynee_128kbps",
    ),
    (
        "ahmed_ibn_ali_al_ajamy_128kbps",
        "أحمد بن علي العجمي",
        "ahmed_ibn_ali_al_ajamy_128kbps",
    ),
    (
        "khalefa_al_tunaiji_64kbps",
        "خليفة الطناجي",
        "khalefa_al_tunaiji_64kbps",
    ),
    ("Ayman_Sowaid_64kbps", "أيمن سويد", "Ayman_Sowaid_64kbps"),
    ("Nabil_Rifa3i_48kbps", "نبيل رفاعي", "Nabil_Rifa3i_48kbps"),
    ("Parhizgar_48kbps", "برهيزجار", "Parhizgar_48kbps"),
    (
        "Karim_Mansoori_40kbps",
        "كريم منصوري",
        "Karim_Mansoori_40kbps",
    ),
];

#[derive(Debug, Clone, Serialize, Default)]
pub struct ImportResult {
    pub reciter_id: String,
    pub imported: u32,
    pub skipped: u32,
}

pub fn default_reciters() -> Vec<Reciter> {
    PRESETS
        .iter()
        .map(|(id, name, folder)| Reciter {
            id: (*id).to_string(),
            name: (*name).to_string(),
            builtin: *id == BUILTIN_ID,
            preset: true,
            folder: Some((*folder).to_string()),
        })
        .collect()
}

/// True when `reciter_id` is one of the built-in everyayah presets.
pub fn is_preset(reciter_id: &str) -> bool {
    PRESETS.iter().any(|(id, _, _)| *id == reciter_id)
}

/// All reciters: the built-in presets plus any saved local imports (deduped).
pub fn all_reciters() -> Vec<Reciter> {
    let mut list = default_reciters();
    for r in load() {
        if !list.iter().any(|x| x.id == r.id) {
            list.push(r);
        }
    }
    list
}

/// everyayah source folder for a reciter (empty when it has no remote source).
///
/// Presets are resolved from the static table without touching disk, so per-ayah
/// URL building does not re-parse `reciters.json` for every ayah.
pub fn folder_for(reciter_id: &str) -> String {
    if reciter_id.is_empty() || reciter_id == BUILTIN_ID {
        return BUILTIN_FOLDER.to_string();
    }
    for (id, _, folder) in PRESETS {
        if *id == reciter_id {
            return (*folder).to_string();
        }
    }
    for r in load() {
        if r.id == reciter_id {
            return r.folder.clone().unwrap_or_default();
        }
    }
    String::new()
}

/// User-imported reciters saved in `reciters.json` (empty when none).
///
/// Only user reciters are persisted here; the built-in everyayah presets are
/// resolved from the static [`PRESETS`] table and merged in by
/// [`all_reciters`]. This keeps the presets read-only and prevents an import
/// from ever overwriting/merging into one.
pub fn load() -> Vec<Reciter> {
    storage::load_json(&storage::reciters_path())
}

/// Remove all user-imported reciters from the registry (their audio is deleted
/// separately). Presets are unaffected because they are not stored here.
pub fn clear_imported() -> AppResult<()> {
    save(&[])
}

pub fn save(list: &[Reciter]) -> AppResult<()> {
    storage::save_json(&storage::reciters_path(), list)
}

/// Directory that holds a reciter's audio. The builtin reciter uses the
/// legacy root so existing downloads are not orphaned.
pub fn audio_dir(reciter_id: &str) -> PathBuf {
    if reciter_id.is_empty() || reciter_id == BUILTIN_ID {
        storage::audio_dir()
    } else {
        storage::audio_dir().join("reciters").join(reciter_id)
    }
}

pub fn audio_path(reciter_id: &str, surah: u16, ayah: u16) -> PathBuf {
    audio_dir(reciter_id)
        .join(format!("{:03}", surah))
        .join(format!("{:03}.mp3", ayah))
}

pub fn is_downloaded(reciter_id: &str, surah: u16, ayah: u16) -> bool {
    let p = audio_path(reciter_id, surah, ayah);
    p.exists() && p.metadata().map(|m| m.len() > 1000).unwrap_or(false)
}

/// Path of a whole-surah audio file (imported as `NNN.mp3`).
pub fn full_path(reciter_id: &str, surah: u16) -> PathBuf {
    audio_dir(reciter_id)
        .join(format!("{:03}", surah))
        .join("full.mp3")
}

/// True when a whole-surah file has been imported for this surah.
pub fn has_full(reciter_id: &str, surah: u16) -> bool {
    let p = full_path(reciter_id, surah);
    p.exists() && p.metadata().map(|m| m.len() > 1000).unwrap_or(false)
}

/// One ayah's timing within a whole-surah file.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AyahTiming {
    pub ayah: u16,
    pub start_ms: u64,
    pub end_ms: u64,
}

/// Per-ayah timing map for a whole-surah file.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Timing {
    pub surah: u16,
    pub ayahs: Vec<AyahTiming>,
    /// How this map was produced: "imported" | "tap" | "manual".
    #[serde(default)]
    pub method: Option<String>,
}

/// Path of the timing JSON for a whole-surah file.
pub fn timing_path(reciter_id: &str, surah: u16) -> PathBuf {
    audio_dir(reciter_id)
        .join(format!("{:03}", surah))
        .join("timing.json")
}

/// Load the timing map for a surah, or `None` when absent/invalid.
pub fn load_timing(reciter_id: &str, surah: u16) -> Option<Timing> {
    let s = std::fs::read_to_string(timing_path(reciter_id, surah)).ok()?;
    serde_json::from_str(&s).ok()
}

fn json_ms(entry: &serde_json::Value, key: &str) -> u64 {
    entry
        .get(key)
        .and_then(|x| x.as_u64())
        .or_else(|| entry.get(format!("{key}_ms")).and_then(|x| x.as_u64()))
        .unwrap_or(0)
}

/// Parse a ready-made timing JSON in one of several common shapes:
/// - `{ "surah": 1, "ayahs": [ { "ayah": 1, "start_ms": 0, "end_ms": 5200 } ] }`
/// - `{ "segments": [ { "surah": 1, "ayah": 1, "start": 0, "end": 5200 } ] }`
/// - a top-level array of `{ "start", "end" }` (ayah = position + 1)
pub fn parse_timing_json(s: &str) -> Option<Timing> {
    let v: serde_json::Value = serde_json::from_str(s).ok()?;
    let surah = v.get("surah").and_then(|x| x.as_u64()).unwrap_or(0) as u16;

    // Borrow the array from `v` instead of cloning it.
    let empty: Vec<serde_json::Value> = Vec::new();
    let arr: &Vec<serde_json::Value> = if let Some(a) = v.get("ayahs").and_then(|a| a.as_array()) {
        a
    } else if let Some(a) = v.get("segments").and_then(|a| a.as_array()) {
        a
    } else if v.is_array() {
        v.as_array().unwrap_or(&empty)
    } else {
        return None;
    };

    // Cap the number of rows so a malformed/huge file cannot exhaust memory or
    // freeze the UI when the timings are later rendered.
    const MAX_AYAHS: usize = 2000;
    let mut ayahs = Vec::new();
    for (i, e) in arr.iter().take(MAX_AYAHS).enumerate() {
        let ayah = e
            .get("ayah")
            .and_then(|x| x.as_u64())
            .map(|x| x as u16)
            .unwrap_or((i + 1) as u16);
        ayahs.push(AyahTiming {
            ayah,
            start_ms: json_ms(e, "start"),
            end_ms: json_ms(e, "end"),
        });
    }
    Some(Timing {
        surah,
        ayahs,
        method: Some("imported".into()),
    })
}

/// Import a ready-made timing JSON file and attach it to a surah.
pub fn import_timing_file(reciter_id: &str, path: &str) -> AppResult<Timing> {
    let s = std::fs::read_to_string(path)?;
    let mut t = parse_timing_json(&s)
        .ok_or_else(|| AppError::Invalid("unrecognised timing json".into()))?;
    if t.surah == 0 {
        // Derive the surah from the file name (e.g. `001.json`).
        let fname = Path::new(path)
            .file_name()
            .and_then(|f| f.to_str())
            .unwrap_or("");
        if let Some(Entry::Full(surah)) = parse_entry(fname) {
            t.surah = surah;
        }
    }
    if t.surah == 0 || !valid_surah(t.surah) {
        return Err(AppError::Invalid("missing/invalid surah".into()));
    }
    t.ayahs.retain(|a| valid_ayah(t.surah, a.ayah));
    t.ayahs.sort_by_key(|a| a.ayah);
    if t.ayahs.is_empty() {
        return Err(AppError::Invalid("no valid ayah timings".into()));
    }
    save_timing(reciter_id, &t)?;
    Ok(t)
}

/// Persist the timing map for a surah, after validating it.
pub fn save_timing(reciter_id: &str, timing: &Timing) -> AppResult<()> {
    if !valid_surah(timing.surah) {
        return Err(AppError::Invalid(format!(
            "invalid surah: {}",
            timing.surah
        )));
    }
    let mut clean = timing.clone();
    clean.ayahs.retain(|a| valid_ayah(timing.surah, a.ayah));
    clean.ayahs.sort_by_key(|a| a.ayah);
    clean.ayahs.dedup_by_key(|a| a.ayah);
    if clean.ayahs.is_empty() {
        return Err(AppError::Invalid("no valid ayah timings".into()));
    }
    storage::save_json(&timing_path(reciter_id, timing.surah), &clean)
}

/// True when a valid timing map exists for this surah.
pub fn has_timing(reciter_id: &str, surah: u16) -> bool {
    let p = timing_path(reciter_id, surah);
    p.exists() && load_timing(reciter_id, surah).is_some()
}

/// A parsed import file name.
enum Entry {
    /// Per-ayah file `SSSSSAAAA.mp3`.
    Ayah(u16, u16),
    /// Whole-surah file `NNN.mp3`.
    Full(u16),
}

/// Parse an import file name into an [`Entry`].
///
/// Accepts per-ayah `SSSSSAAAA.mp3` (6 leading digits) and whole-surah files
/// whose name starts with 1-3 digits (e.g. `001.mp3`, `1.mp3`,
/// `001 - الفاتحة.mp3`). Trailing text after the leading digits is ignored.
fn parse_entry(name: &str) -> Option<Entry> {
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let digits: String = stem
        .trim()
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    match digits.len() {
        6 => {
            let surah: u16 = digits[0..3].parse().ok()?;
            let ayah: u16 = digits[3..6].parse().ok()?;
            Some(Entry::Ayah(surah, ayah))
        }
        1..=3 => {
            let surah: u16 = digits.parse().ok()?;
            Some(Entry::Full(surah))
        }
        _ => None,
    }
}

/// True when `surah` is a real surah of the Quran.
fn valid_surah(surah: u16) -> bool {
    quran_data::surah_info(surah).is_some()
}

/// True when `(surah, ayah)` is a real ayah of the Quran.
fn valid_ayah(surah: u16, ayah: u16) -> bool {
    quran_data::surah_info(surah)
        .map(|i| ayah >= 1 && ayah <= i.ayah_count)
        .unwrap_or(false)
}

fn copy_ayah(src: &Path, dest_dir: &Path, surah: u16, ayah: u16) -> AppResult<()> {
    let dest = dest_dir
        .join(format!("{:03}", surah))
        .join(format!("{:03}.mp3", ayah));
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(src, &dest)?;
    Ok(())
}

/// Copy a whole-surah file into `dest_dir` (kept as-is; playback decodes on
/// the fly, which is fast and memory-light even for large files).
fn copy_full(src: &Path, dest_dir: &Path, surah: u16) -> AppResult<()> {
    let dir = dest_dir.join(format!("{:03}", surah));
    std::fs::create_dir_all(&dir)?;
    let dest = dir.join("full.mp3");
    std::fs::copy(src, &dest)?;

    // Pick up a sibling timing JSON (e.g. `001.json` next to `001.mp3`). Use the
    // same flexible parser as `import_timing_file` so `segments`/array shapes and
    // a missing `surah` (derived from the file name) are handled consistently.
    let json = src.with_extension("json");
    if json.exists()
        && let Ok(s) = std::fs::read_to_string(&json)
        && let Some(mut t) = parse_timing_json(&s)
    {
        if t.surah == 0 {
            t.surah = surah;
        }
        if valid_surah(t.surah) {
            t.ayahs.retain(|a| valid_ayah(t.surah, a.ayah));
            t.ayahs.sort_by_key(|a| a.ayah);
            if !t.ayahs.is_empty() {
                storage::save_json(&dir.join("timing.json"), &t)?;
            }
        }
    }
    Ok(())
}

/// Import one file into `dest`. Returns `true` when the file was recognised
/// and stored. A file that is recognised but cannot be converted (e.g. an
/// undecodable audio file) is skipped rather than aborting the whole import.
fn import_file(src: &Path, dest: &Path) -> AppResult<bool> {
    let fname = src.file_name().and_then(|f| f.to_str()).unwrap_or("");
    match parse_entry(fname) {
        Some(Entry::Ayah(s, a)) if valid_ayah(s, a) => {
            copy_ayah(src, dest, s, a)?;
            Ok(true)
        }
        Some(Entry::Full(s)) if valid_surah(s) => match copy_full(src, dest, s) {
            Ok(()) => Ok(true),
            Err(_) => Ok(false),
        },
        _ => Ok(false),
    }
}

fn make_id(name: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);

    let slug: String = name
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    // A process-wide counter guarantees uniqueness even for ids created in the
    // same nanosecond (the previous `nanos % 1_000_000` collided frequently).
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let base = if slug.is_empty() {
        "reciter".to_string()
    } else {
        slug
    };
    format!("{base}-{nanos:x}{seq:x}")
}

/// A reciter id must be a single safe path component (no separators, no `..`).
/// The builtin id is allowed here (it is a valid import target); deletion of the
/// builtin/presets is blocked separately in [`delete_reciter`].
fn valid_reciter_id(id: &str) -> bool {
    !id.is_empty()
        && !id.contains("..")
        && !id.contains('/')
        && !id.contains('\\')
        && id
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
}

/// Safety bounds for a recursive import so picking a huge directory (e.g. `/`)
/// cannot exhaust the disk or hang the app.
const MAX_IMPORT_FILES: u32 = 50_000;
const MAX_IMPORT_BYTES: u64 = 32 * 1024 * 1024 * 1024; // 32 GiB
const MAX_IMPORT_DEPTH: usize = 64;

/// Recursively import every recognised audio file under `root` into `dest`.
///
/// Symlinks are not followed, and the walk stops once the file-count, total-byte
/// or depth bound is reached.
fn import_tree(root: &Path, dest: &Path) -> AppResult<(u32, u32)> {
    let mut imported = 0;
    let mut skipped = 0;
    let mut total_bytes = 0u64;
    let mut stack = vec![(root.to_path_buf(), 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > MAX_IMPORT_DEPTH {
            continue;
        }
        let rd = match std::fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for e in rd.flatten() {
            let p = e.path();
            let ft = match e.file_type() {
                Ok(t) => t,
                Err(_) => continue,
            };
            if ft.is_symlink() {
                skipped += 1;
                continue;
            }
            if ft.is_dir() {
                stack.push((p, depth + 1));
                continue;
            }
            if !ft.is_file() {
                skipped += 1;
                continue;
            }
            if imported >= MAX_IMPORT_FILES {
                return Ok((imported, skipped));
            }
            let size = e.metadata().map(|m| m.len()).unwrap_or(0);
            if total_bytes.saturating_add(size) > MAX_IMPORT_BYTES {
                return Ok((imported, skipped));
            }
            if import_file(&p, dest)? {
                imported += 1;
                total_bytes = total_bytes.saturating_add(size);
            } else {
                skipped += 1;
            }
        }
    }
    Ok((imported, skipped))
}

/// Create a new reciter named `name` and import all matching files under
/// `folder`. If a reciter with the same name already exists, files are merged
/// into it instead of creating a duplicate.
pub fn import_reciter(name: String, folder: &str) -> AppResult<ImportResult> {
    let root = PathBuf::from(folder);
    if !root.is_dir() {
        return Err(AppError::NotFound(format!("folder: {}", root.display())));
    }
    let mut list = load();
    let res = if let Some(existing) = list.iter().find(|r| r.name == name) {
        let id = existing.id.clone();
        let dest = audio_dir(&id);
        let (imported, skipped) = import_tree(&root, &dest)?;
        ImportResult {
            reciter_id: id,
            imported,
            skipped,
        }
    } else {
        let id = make_id(&name);
        list.push(Reciter {
            id: id.clone(),
            name,
            builtin: false,
            preset: false,
            folder: None,
        });
        save(&list)?;
        let dest = audio_dir(&id);
        let (imported, skipped) = import_tree(&root, &dest)?;
        ImportResult {
            reciter_id: id,
            imported,
            skipped,
        }
    };
    write_meta(&res.reciter_id);
    Ok(res)
}

/// Write `meta.json` (export/transfer metadata only — `library.json` stays the
/// source of truth) describing an imported reciter's audio directory.
fn write_meta(reciter_id: &str) {
    let list = load();
    let Some(r) = list.iter().find(|r| r.id == reciter_id) else {
        return;
    };
    let dir = audio_dir(reciter_id);
    let surahs = quran_data::SURAHS
        .iter()
        .filter(|s| has_full(reciter_id, s.number) || surah_ready(reciter_id, s.number))
        .count();
    let with_timing = quran_data::SURAHS
        .iter()
        .filter(|s| has_timing(reciter_id, s.number))
        .count();
    let created_unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let meta = serde_json::json!({
        "schema": 1,
        "id": r.id,
        "name": r.name,
        "source": "import",
        "created_unix": created_unix,
        "surahs": surahs,
        "with_timing": with_timing,
    });
    let _ = storage::save_json(&dir.join("meta.json"), &meta);
}

/// Extract a `.zip` audio pack into `dest`, skipping any entry that would
/// escape the destination (zip-slip protection via `enclosed_name`).
fn extract_zip(archive: &std::path::Path, dest: &std::path::Path) -> AppResult<()> {
    let file = std::fs::File::open(archive)
        .map_err(|e| AppError::Other(format!("open zip '{}': {e}", archive.display())))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|e| AppError::Other(format!("read zip '{}': {e}", archive.display())))?;
    std::fs::create_dir_all(dest)?;
    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| AppError::Other(format!("zip entry {i}: {e}")))?;
        // `enclosed_name` returns None for absolute or `..`-traversing paths.
        let Some(rel) = entry.enclosed_name() else {
            continue;
        };
        let out = dest.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out)?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut o = std::fs::File::create(&out)?;
        std::io::copy(&mut entry, &mut o)?;
    }
    Ok(())
}

/// Import a reciter from a `.zip` audio pack (downloaded on a connected
/// device and transferred offline via USB/SD). Extracts to a temp dir, then
/// imports the extracted files with the normal folder importer.
pub fn import_reciter_archive(name: String, archive: &str) -> AppResult<ImportResult> {
    let tmp = storage::cache_dir().join("import_zip_tmp");
    let _ = std::fs::remove_dir_all(&tmp);
    extract_zip(std::path::Path::new(archive), &tmp)?;
    let res = import_reciter(name, tmp.to_str().unwrap_or(""));
    let _ = std::fs::remove_dir_all(&tmp);
    res
}

/// Import files and/or folders (named `SSSSSAAAA.mp3` or `NNN.mp3`) into an
/// existing reciter.
pub fn import_paths(reciter_id: &str, paths: &[String]) -> AppResult<ImportResult> {
    if !valid_reciter_id(reciter_id) {
        return Err(AppError::Invalid(format!(
            "invalid reciter id: {reciter_id}"
        )));
    }
    let dest = audio_dir(reciter_id);
    let mut imported = 0;
    let mut skipped = 0;
    for p in paths {
        let pb = PathBuf::from(p);
        if pb.is_dir() {
            let (i, s) = import_tree(&pb, &dest)?;
            imported += i;
            skipped += s;
        } else if import_file(&pb, &dest)? {
            imported += 1;
        } else {
            skipped += 1;
        }
    }
    write_meta(reciter_id);
    Ok(ImportResult {
        reciter_id: reciter_id.to_string(),
        imported,
        skipped,
    })
}

/// True when a surah is ready to play offline (full file, timing, or all per-ayah files).
pub fn surah_ready(reciter_id: &str, surah: u16) -> bool {
    if has_timing(reciter_id, surah) || has_full(reciter_id, surah) {
        return true;
    }
    let count = quran_data::surah_info(surah)
        .map(|i| i.ayah_count)
        .unwrap_or(0);
    count > 0 && (1..=count).all(|a| is_downloaded(reciter_id, surah, a))
}

/// Remove an imported reciter and its audio. The builtin reciter and the
/// read-only everyayah presets are kept (presets have no user data to delete).
pub fn delete_reciter(reciter_id: &str) -> AppResult<()> {
    if reciter_id.is_empty() || reciter_id == BUILTIN_ID || is_preset(reciter_id) {
        return Ok(());
    }
    if !valid_reciter_id(reciter_id) {
        return Err(AppError::Invalid(format!(
            "invalid reciter id: {reciter_id}"
        )));
    }
    let dir = audio_dir(reciter_id);
    if dir.exists() {
        std::fs::remove_dir_all(&dir)?;
    }
    let mut list = load();
    list.retain(|r| r.id != reciter_id);
    save(&list)
}

#[derive(Debug, Clone, Serialize)]
pub struct RejectedFile {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SurahScan {
    pub surah: u16,
    /// "per_ayah" | "whole_with_timing" | "whole_needs_timing"
    pub kind: String,
    pub file: String,
    pub expected_ayahs: u16,
    pub present_ayahs: u16,
    pub missing_ayahs: Vec<u16>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScanReport {
    pub total_files: usize,
    pub per_ayah: Vec<SurahScan>,
    pub whole_with_timing: Vec<SurahScan>,
    pub whole_needs_timing: Vec<SurahScan>,
    pub rejected: Vec<RejectedFile>,
}

/// Scan a folder (recursively, bounded) and classify its audio files without
/// copying anything:
/// - (a) per-ayah `SSSAAA.mp3` → `per_ayah`
/// - (b) whole `NNN.mp3` + sibling `NNN.json` → `whole_with_timing`
/// - (c) whole `NNN.mp3` only → `whole_needs_timing`
///
/// Non-matching `.mp3`/`.json` files are reported in `rejected` with a reason.
pub fn scan_import_folder(root: &str) -> AppResult<ScanReport> {
    use std::collections::{BTreeMap, BTreeSet};
    let root = PathBuf::from(root);
    if !root.is_dir() {
        return Err(AppError::NotFound(format!("folder: {}", root.display())));
    }
    let mut report = ScanReport {
        total_files: 0,
        per_ayah: Vec::new(),
        whole_with_timing: Vec::new(),
        whole_needs_timing: Vec::new(),
        rejected: Vec::new(),
    };
    let mut per_ayah_map: BTreeMap<u16, BTreeSet<u16>> = BTreeMap::new();
    let mut per_ayah_file: BTreeMap<u16, String> = BTreeMap::new();
    let mut files = 0u32;
    let mut stack = vec![(root, 0usize)];
    while let Some((dir, depth)) = stack.pop() {
        if depth > MAX_IMPORT_DEPTH {
            continue;
        }
        let rd = match std::fs::read_dir(&dir) {
            Ok(r) => r,
            Err(_) => continue,
        };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push((p, depth + 1));
                continue;
            }
            files += 1;
            if files > MAX_IMPORT_FILES {
                break;
            }
            let name = e.file_name().to_string_lossy().to_string();
            match parse_entry(&name) {
                Some(Entry::Ayah(s, a)) if valid_ayah(s, a) => {
                    per_ayah_map.entry(s).or_default().insert(a);
                    per_ayah_file.entry(s).or_insert(name.clone());
                }
                Some(Entry::Full(s)) if valid_surah(s) => {
                    let has_timing = p.with_extension("json").exists();
                    let expected = quran_data::surah_info(s).map(|i| i.ayah_count).unwrap_or(0);
                    let scan = SurahScan {
                        surah: s,
                        kind: if has_timing {
                            "whole_with_timing"
                        } else {
                            "whole_needs_timing"
                        }
                        .into(),
                        file: name,
                        expected_ayahs: expected,
                        present_ayahs: 0,
                        missing_ayahs: Vec::new(),
                    };
                    if has_timing {
                        report.whole_with_timing.push(scan);
                    } else {
                        report.whole_needs_timing.push(scan);
                    }
                }
                _ => {
                    let lower = name.to_lowercase();
                    if lower.ends_with(".mp3") || lower.ends_with(".json") {
                        report.rejected.push(RejectedFile {
                            name,
                            reason: "unrecognized file name".into(),
                        });
                    }
                }
            }
        }
    }
    for (s, set) in per_ayah_map {
        let expected = quran_data::surah_info(s).map(|i| i.ayah_count).unwrap_or(0);
        let missing: Vec<u16> = (1..=expected).filter(|a| !set.contains(a)).collect();
        report.per_ayah.push(SurahScan {
            surah: s,
            kind: "per_ayah".into(),
            file: per_ayah_file.get(&s).cloned().unwrap_or_default(),
            expected_ayahs: expected,
            present_ayahs: set.len() as u16,
            missing_ayahs: missing,
        });
    }
    report.total_files = files as usize;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_import_names() {
        assert!(matches!(
            parse_entry("002255.mp3"),
            Some(Entry::Ayah(2, 255))
        ));
        assert!(matches!(parse_entry("001001.mp3"), Some(Entry::Ayah(1, 1))));
        assert!(matches!(
            parse_entry("114006.mp3"),
            Some(Entry::Ayah(114, 6))
        ));
        assert!(matches!(parse_entry("001.mp3"), Some(Entry::Full(1))));
        assert!(matches!(parse_entry("002.mp3"), Some(Entry::Full(2))));
        assert!(matches!(parse_entry("1.mp3"), Some(Entry::Full(1))));
        assert!(matches!(
            parse_entry("001 - الفاتحة.mp3"),
            Some(Entry::Full(1))
        ));
        assert!(parse_entry("foo.mp3").is_none());
        assert!(parse_entry("00100.mp3").is_none());
    }

    #[test]
    fn parse_timing_formats() {
        let a = parse_timing_json(r#"{"surah":1,"ayahs":[{"ayah":1,"start_ms":0,"end_ms":4000}]}"#)
            .unwrap();
        assert_eq!(a.surah, 1);
        assert_eq!(a.ayahs[0].end_ms, 4000);

        let b = parse_timing_json(r#"{"segments":[{"surah":1,"ayah":2,"start":100,"end":900}]}"#)
            .unwrap();
        assert_eq!(b.ayahs[0].ayah, 2);
        assert_eq!(b.ayahs[0].start_ms, 100);

        let c = parse_timing_json(r#"[{"start":0,"end":500},{"start":500,"end":1000}]"#).unwrap();
        assert_eq!(c.ayahs.len(), 2);
        assert_eq!(c.ayahs[1].ayah, 2);
    }

    #[test]
    fn audio_path_scopes_by_reciter() {
        let builtin = audio_path(BUILTIN_ID, 2, 255);
        assert!(builtin.to_string_lossy().ends_with("002/255.mp3"));
        let other = audio_path("abc-000001", 2, 255);
        assert!(
            other
                .to_string_lossy()
                .ends_with("reciters/abc-000001/002/255.mp3")
        );
    }
}
