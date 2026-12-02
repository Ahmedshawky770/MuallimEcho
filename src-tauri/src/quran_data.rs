use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurahInfo {
    pub number: u16,
    pub name_ar: &'static str,
    pub ayah_count: u16,
    pub revelation: &'static str,
}

pub const SURAHS: [SurahInfo; 114] = [
    SurahInfo {
        number: 1,
        name_ar: "سُورَةُ ٱلْفَاتِحَةِ",
        ayah_count: 7,
        revelation: "Makki",
    },
    SurahInfo {
        number: 2,
        name_ar: "سُورَةُ البَقَرَةِ",
        ayah_count: 286,
        revelation: "Madani",
    },
    SurahInfo {
        number: 3,
        name_ar: "سُورَةُ آلِ عِمۡرَانَ",
        ayah_count: 200,
        revelation: "Madani",
    },
    SurahInfo {
        number: 4,
        name_ar: "سُورَةُ النِّسَاءِ",
        ayah_count: 176,
        revelation: "Madani",
    },
    SurahInfo {
        number: 5,
        name_ar: "سُورَةُ المَائـِدَةِ",
        ayah_count: 120,
        revelation: "Madani",
    },
    SurahInfo {
        number: 6,
        name_ar: "سُورَةُ الأَنۡعَامِ",
        ayah_count: 165,
        revelation: "Makki",
    },
    SurahInfo {
        number: 7,
        name_ar: "سُورَةُ الأَعۡرَافِ",
        ayah_count: 206,
        revelation: "Makki",
    },
    SurahInfo {
        number: 8,
        name_ar: "سُورَةُ الأَنفَالِ",
        ayah_count: 75,
        revelation: "Madani",
    },
    SurahInfo {
        number: 9,
        name_ar: "سُورَةُ التَّوۡبَةِ",
        ayah_count: 129,
        revelation: "Madani",
    },
    SurahInfo {
        number: 10,
        name_ar: "سُورَةُ يُونُسَ",
        ayah_count: 109,
        revelation: "Makki",
    },
    SurahInfo {
        number: 11,
        name_ar: "سُورَةُ هُودٍ",
        ayah_count: 123,
        revelation: "Makki",
    },
    SurahInfo {
        number: 12,
        name_ar: "سُورَةُ يُوسُفَ",
        ayah_count: 111,
        revelation: "Makki",
    },
    SurahInfo {
        number: 13,
        name_ar: "سُورَةُ الرَّعۡدِ",
        ayah_count: 43,
        revelation: "Madani",
    },
    SurahInfo {
        number: 14,
        name_ar: "سُورَةُ إِبۡرَاهِيمَ",
        ayah_count: 52,
        revelation: "Makki",
    },
    SurahInfo {
        number: 15,
        name_ar: "سُورَةُ الحِجۡرِ",
        ayah_count: 99,
        revelation: "Makki",
    },
    SurahInfo {
        number: 16,
        name_ar: "سُورَةُ النَّحۡلِ",
        ayah_count: 128,
        revelation: "Makki",
    },
    SurahInfo {
        number: 17,
        name_ar: "سُورَةُ الإِسۡرَاءِ",
        ayah_count: 111,
        revelation: "Makki",
    },
    SurahInfo {
        number: 18,
        name_ar: "سُورَةُ الكَهۡفِ",
        ayah_count: 110,
        revelation: "Makki",
    },
    SurahInfo {
        number: 19,
        name_ar: "سُورَةُ مَرۡيَمَ",
        ayah_count: 98,
        revelation: "Makki",
    },
    SurahInfo {
        number: 20,
        name_ar: "سُورَةُ طه",
        ayah_count: 135,
        revelation: "Makki",
    },
    SurahInfo {
        number: 21,
        name_ar: "سُورَةُ الأَنبِيَاءِ",
        ayah_count: 112,
        revelation: "Makki",
    },
    SurahInfo {
        number: 22,
        name_ar: "سُورَةُ الحَجِّ",
        ayah_count: 78,
        revelation: "Madani",
    },
    SurahInfo {
        number: 23,
        name_ar: "سُورَةُ المُؤۡمِنُونَ",
        ayah_count: 118,
        revelation: "Makki",
    },
    SurahInfo {
        number: 24,
        name_ar: "سُورَةُ النُّورِ",
        ayah_count: 64,
        revelation: "Madani",
    },
    SurahInfo {
        number: 25,
        name_ar: "سُورَةُ الفُرۡقَانِ",
        ayah_count: 77,
        revelation: "Makki",
    },
    SurahInfo {
        number: 26,
        name_ar: "سُورَةُ الشُّعَرَاءِ",
        ayah_count: 227,
        revelation: "Makki",
    },
    SurahInfo {
        number: 27,
        name_ar: "سُورَةُ النَّمۡلِ",
        ayah_count: 93,
        revelation: "Makki",
    },
    SurahInfo {
        number: 28,
        name_ar: "سُورَةُ القَصَصِ",
        ayah_count: 88,
        revelation: "Makki",
    },
    SurahInfo {
        number: 29,
        name_ar: "سُورَةُ العَنكَبُوتِ",
        ayah_count: 69,
        revelation: "Makki",
    },
    SurahInfo {
        number: 30,
        name_ar: "سُورَةُ الرُّومِ",
        ayah_count: 60,
        revelation: "Makki",
    },
    SurahInfo {
        number: 31,
        name_ar: "سُورَةُ لُقۡمَانَ",
        ayah_count: 34,
        revelation: "Makki",
    },
    SurahInfo {
        number: 32,
        name_ar: "سُورَةُ السَّجۡدَةِ",
        ayah_count: 30,
        revelation: "Makki",
    },
    SurahInfo {
        number: 33,
        name_ar: "سُورَةُ الأَحۡزَابِ",
        ayah_count: 73,
        revelation: "Madani",
    },
    SurahInfo {
        number: 34,
        name_ar: "سُورَةُ سَبَإٍ",
        ayah_count: 54,
        revelation: "Makki",
    },
    SurahInfo {
        number: 35,
        name_ar: "سُورَةُ فَاطِرٍ",
        ayah_count: 45,
        revelation: "Makki",
    },
    SurahInfo {
        number: 36,
        name_ar: "سُورَةُ يسٓ",
        ayah_count: 83,
        revelation: "Makki",
    },
    SurahInfo {
        number: 37,
        name_ar: "سُورَةُ الصَّافَّاتِ",
        ayah_count: 182,
        revelation: "Makki",
    },
    SurahInfo {
        number: 38,
        name_ar: "سُورَةُ صٓ",
        ayah_count: 88,
        revelation: "Makki",
    },
    SurahInfo {
        number: 39,
        name_ar: "سُورَةُ الزُّمَرِ",
        ayah_count: 75,
        revelation: "Makki",
    },
    SurahInfo {
        number: 40,
        name_ar: "سُورَةُ غَافِرٍ",
        ayah_count: 85,
        revelation: "Makki",
    },
    SurahInfo {
        number: 41,
        name_ar: "سُورَةُ فُصِّلَتۡ",
        ayah_count: 54,
        revelation: "Makki",
    },
    SurahInfo {
        number: 42,
        name_ar: "سُورَةُ الشُّورَىٰ",
        ayah_count: 53,
        revelation: "Makki",
    },
    SurahInfo {
        number: 43,
        name_ar: "سُورَةُ الزُّخۡرُفِ",
        ayah_count: 89,
        revelation: "Makki",
    },
    SurahInfo {
        number: 44,
        name_ar: "سُورَةُ الدُّخَانِ",
        ayah_count: 59,
        revelation: "Makki",
    },
    SurahInfo {
        number: 45,
        name_ar: "سُورَةُ الجَاثِيَةِ",
        ayah_count: 37,
        revelation: "Makki",
    },
    SurahInfo {
        number: 46,
        name_ar: "سُورَةُ الأَحۡقَافِ",
        ayah_count: 35,
        revelation: "Makki",
    },
    SurahInfo {
        number: 47,
        name_ar: "سُورَةُ مُحَمَّدٍ",
        ayah_count: 38,
        revelation: "Madani",
    },
    SurahInfo {
        number: 48,
        name_ar: "سُورَةُ الفَتۡحِ",
        ayah_count: 29,
        revelation: "Madani",
    },
    SurahInfo {
        number: 49,
        name_ar: "سُورَةُ الحُجُرَاتِ",
        ayah_count: 18,
        revelation: "Madani",
    },
    SurahInfo {
        number: 50,
        name_ar: "سُورَةُ قٓ",
        ayah_count: 45,
        revelation: "Makki",
    },
    SurahInfo {
        number: 51,
        name_ar: "سُورَةُ الذَّارِيَاتِ",
        ayah_count: 60,
        revelation: "Makki",
    },
    SurahInfo {
        number: 52,
        name_ar: "سُورَةُ الطُّورِ",
        ayah_count: 49,
        revelation: "Makki",
    },
    SurahInfo {
        number: 53,
        name_ar: "سُورَةُ النَّجۡمِ",
        ayah_count: 62,
        revelation: "Makki",
    },
    SurahInfo {
        number: 54,
        name_ar: "سُورَةُ القَمَرِ",
        ayah_count: 55,
        revelation: "Makki",
    },
    SurahInfo {
        number: 55,
        name_ar: "سُورَةُ الرَّحۡمَٰن",
        ayah_count: 78,
        revelation: "Madani",
    },
    SurahInfo {
        number: 56,
        name_ar: "سُورَةُ الوَاقِعَةِ",
        ayah_count: 96,
        revelation: "Makki",
    },
    SurahInfo {
        number: 57,
        name_ar: "سُورَةُ الحَدِيدِ",
        ayah_count: 29,
        revelation: "Madani",
    },
    SurahInfo {
        number: 58,
        name_ar: "سُورَةُ المُجَادلَةِ",
        ayah_count: 22,
        revelation: "Madani",
    },
    SurahInfo {
        number: 59,
        name_ar: "سُورَةُ الحَشۡرِ",
        ayah_count: 24,
        revelation: "Madani",
    },
    SurahInfo {
        number: 60,
        name_ar: "سُورَةُ المُمۡتَحنَةِ",
        ayah_count: 13,
        revelation: "Madani",
    },
    SurahInfo {
        number: 61,
        name_ar: "سُورَةُ الصَّفِّ",
        ayah_count: 14,
        revelation: "Madani",
    },
    SurahInfo {
        number: 62,
        name_ar: "سُورَةُ الجُمُعَةِ",
        ayah_count: 11,
        revelation: "Madani",
    },
    SurahInfo {
        number: 63,
        name_ar: "سُورَةُ المُنَافِقُونَ",
        ayah_count: 11,
        revelation: "Madani",
    },
    SurahInfo {
        number: 64,
        name_ar: "سُورَةُ التَّغَابُنِ",
        ayah_count: 18,
        revelation: "Madani",
    },
    SurahInfo {
        number: 65,
        name_ar: "سُورَةُ الطَّلَاقِ",
        ayah_count: 12,
        revelation: "Madani",
    },
    SurahInfo {
        number: 66,
        name_ar: "سُورَةُ التَّحۡرِيمِ",
        ayah_count: 12,
        revelation: "Madani",
    },
    SurahInfo {
        number: 67,
        name_ar: "سُورَةُ المُلۡكِ",
        ayah_count: 30,
        revelation: "Makki",
    },
    SurahInfo {
        number: 68,
        name_ar: "سُورَةُ القَلَمِ",
        ayah_count: 52,
        revelation: "Makki",
    },
    SurahInfo {
        number: 69,
        name_ar: "سُورَةُ الحَاقَّةِ",
        ayah_count: 52,
        revelation: "Makki",
    },
    SurahInfo {
        number: 70,
        name_ar: "سُورَةُ المَعَارِجِ",
        ayah_count: 44,
        revelation: "Makki",
    },
    SurahInfo {
        number: 71,
        name_ar: "سُورَةُ نُوحٍ",
        ayah_count: 28,
        revelation: "Makki",
    },
    SurahInfo {
        number: 72,
        name_ar: "سُورَةُ الجِنِّ",
        ayah_count: 28,
        revelation: "Makki",
    },
    SurahInfo {
        number: 73,
        name_ar: "سُورَةُ المُزَّمِّلِ",
        ayah_count: 20,
        revelation: "Makki",
    },
    SurahInfo {
        number: 74,
        name_ar: "سُورَةُ المُدَّثِّرِ",
        ayah_count: 56,
        revelation: "Makki",
    },
    SurahInfo {
        number: 75,
        name_ar: "سُورَةُ القِيَامَةِ",
        ayah_count: 40,
        revelation: "Makki",
    },
    SurahInfo {
        number: 76,
        name_ar: "سُورَةُ الإِنسَانِ",
        ayah_count: 31,
        revelation: "Madani",
    },
    SurahInfo {
        number: 77,
        name_ar: "سُورَةُ المُرۡسَلَاتِ",
        ayah_count: 50,
        revelation: "Makki",
    },
    SurahInfo {
        number: 78,
        name_ar: "سُورَةُ النَّبَإِ",
        ayah_count: 40,
        revelation: "Makki",
    },
    SurahInfo {
        number: 79,
        name_ar: "سُورَةُ النَّازِعَاتِ",
        ayah_count: 46,
        revelation: "Makki",
    },
    SurahInfo {
        number: 80,
        name_ar: "سُورَةُ عَبَسَ",
        ayah_count: 42,
        revelation: "Makki",
    },
    SurahInfo {
        number: 81,
        name_ar: "سُورَةُ التَّكۡوِيرِ",
        ayah_count: 29,
        revelation: "Makki",
    },
    SurahInfo {
        number: 82,
        name_ar: "سُورَةُ الانفِطَارِ",
        ayah_count: 19,
        revelation: "Makki",
    },
    SurahInfo {
        number: 83,
        name_ar: "سُورَةُ المُطَفِّفِينَ",
        ayah_count: 36,
        revelation: "Makki",
    },
    SurahInfo {
        number: 84,
        name_ar: "سُورَةُ الانشِقَاقِ",
        ayah_count: 25,
        revelation: "Makki",
    },
    SurahInfo {
        number: 85,
        name_ar: "سُورَةُ البُرُوجِ",
        ayah_count: 22,
        revelation: "Makki",
    },
    SurahInfo {
        number: 86,
        name_ar: "سُورَةُ الطَّارِقِ",
        ayah_count: 17,
        revelation: "Makki",
    },
    SurahInfo {
        number: 87,
        name_ar: "سُورَةُ الأَعۡلَىٰ",
        ayah_count: 19,
        revelation: "Makki",
    },
    SurahInfo {
        number: 88,
        name_ar: "سُورَةُ الغَاشِيَةِ",
        ayah_count: 26,
        revelation: "Makki",
    },
    SurahInfo {
        number: 89,
        name_ar: "سُورَةُ الفَجۡرِ",
        ayah_count: 30,
        revelation: "Makki",
    },
    SurahInfo {
        number: 90,
        name_ar: "سُورَةُ البَلَدِ",
        ayah_count: 20,
        revelation: "Makki",
    },
    SurahInfo {
        number: 91,
        name_ar: "سُورَةُ الشَّمۡسِ",
        ayah_count: 15,
        revelation: "Makki",
    },
    SurahInfo {
        number: 92,
        name_ar: "سُورَةُ اللَّيۡلِ",
        ayah_count: 21,
        revelation: "Makki",
    },
    SurahInfo {
        number: 93,
        name_ar: "سُورَةُ الضُّحَىٰ",
        ayah_count: 11,
        revelation: "Makki",
    },
    SurahInfo {
        number: 94,
        name_ar: "سُورَةُ الشَّرۡحِ",
        ayah_count: 8,
        revelation: "Makki",
    },
    SurahInfo {
        number: 95,
        name_ar: "سُورَةُ التِّينِ",
        ayah_count: 8,
        revelation: "Makki",
    },
    SurahInfo {
        number: 96,
        name_ar: "سُورَةُ العَلَقِ",
        ayah_count: 19,
        revelation: "Makki",
    },
    SurahInfo {
        number: 97,
        name_ar: "سُورَةُ القَدۡرِ",
        ayah_count: 5,
        revelation: "Makki",
    },
    SurahInfo {
        number: 98,
        name_ar: "سُورَةُ البَيِّنَةِ",
        ayah_count: 8,
        revelation: "Madani",
    },
    SurahInfo {
        number: 99,
        name_ar: "سُورَةُ الزَّلۡزَلَةِ",
        ayah_count: 8,
        revelation: "Madani",
    },
    SurahInfo {
        number: 100,
        name_ar: "سُورَةُ العَادِيَاتِ",
        ayah_count: 11,
        revelation: "Makki",
    },
    SurahInfo {
        number: 101,
        name_ar: "سُورَةُ القَارِعَةِ",
        ayah_count: 11,
        revelation: "Makki",
    },
    SurahInfo {
        number: 102,
        name_ar: "سُورَةُ التَّكَاثُرِ",
        ayah_count: 8,
        revelation: "Makki",
    },
    SurahInfo {
        number: 103,
        name_ar: "سُورَةُ العَصۡرِ",
        ayah_count: 3,
        revelation: "Makki",
    },
    SurahInfo {
        number: 104,
        name_ar: "سُورَةُ الهُمَزَةِ",
        ayah_count: 9,
        revelation: "Makki",
    },
    SurahInfo {
        number: 105,
        name_ar: "سُورَةُ الفِيلِ",
        ayah_count: 5,
        revelation: "Makki",
    },
    SurahInfo {
        number: 106,
        name_ar: "سُورَةُ قُرَيۡشٍ",
        ayah_count: 4,
        revelation: "Makki",
    },
    SurahInfo {
        number: 107,
        name_ar: "سُورَةُ المَاعُونِ",
        ayah_count: 7,
        revelation: "Makki",
    },
    SurahInfo {
        number: 108,
        name_ar: "سُورَةُ الكَوۡثَرِ",
        ayah_count: 3,
        revelation: "Makki",
    },
    SurahInfo {
        number: 109,
        name_ar: "سُورَةُ الكَافِرُونَ",
        ayah_count: 6,
        revelation: "Makki",
    },
    SurahInfo {
        number: 110,
        name_ar: "سُورَةُ النَّصۡرِ",
        ayah_count: 3,
        revelation: "Madani",
    },
    SurahInfo {
        number: 111,
        name_ar: "سُورَةُ المَسَدِ",
        ayah_count: 5,
        revelation: "Makki",
    },
    SurahInfo {
        number: 112,
        name_ar: "سُورَةُ الإِخۡلَاصِ",
        ayah_count: 4,
        revelation: "Makki",
    },
    SurahInfo {
        number: 113,
        name_ar: "سُورَةُ الفَلَقِ",
        ayah_count: 5,
        revelation: "Makki",
    },
    SurahInfo {
        number: 114,
        name_ar: "سُورَةُ النَّاسِ",
        ayah_count: 6,
        revelation: "Makki",
    },
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AyahText {
    pub surah: u16,
    pub ayah: u16,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurahText {
    pub number: u16,
    pub name: String,
    pub english_name: String,
    pub revelation: String,
    pub ayahs: Vec<AyahText>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuranText {
    pub surahs: Vec<SurahText>,
}

#[derive(Deserialize)]
struct RawAyah {
    number: u16,
    text: String,
}
#[derive(Deserialize)]
struct RawSurah {
    number: u16,
    name: String,
    #[serde(rename = "englishName")]
    english_name: String,
    #[serde(rename = "revelationType")]
    revelation_type: String,
    ayahs: Vec<RawAyah>,
}

#[derive(Deserialize)]
struct RawRoot {
    surahs: Vec<RawSurah>,
}

pub fn load_quran_text(path: &Path) -> Result<QuranText, String> {
    let raw = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let root: RawRoot = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let mut surahs = Vec::new();
    for s in root.surahs {
        let mut ayahs = Vec::new();
        for a in s.ayahs {
            ayahs.push(AyahText {
                surah: s.number,
                ayah: a.number,
                text: a.text,
            });
        }
        surahs.push(SurahText {
            number: s.number,
            name: s.name,
            english_name: s.english_name,
            revelation: s.revelation_type,
            ayahs,
        });
    }
    Ok(QuranText { surahs })
}

pub fn ayah_text(qt: &QuranText, surah: u16, ayah: u16) -> Option<String> {
    qt.surahs
        .iter()
        .find(|s| s.number == surah)?
        .ayahs
        .iter()
        .find(|a| a.ayah == ayah)
        .map(|a| a.text.clone())
}

pub fn surah_info(number: u16) -> Option<&'static SurahInfo> {
    SURAHS.iter().find(|s| s.number == number)
}
