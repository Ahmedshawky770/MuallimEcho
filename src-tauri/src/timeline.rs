//! Pure timeline math: builds the cycle plan from ayah durations + settings.
//! No I/O, fully unit-testable.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub extra_seconds: f64,
    pub extra_mode_percent: bool,
    pub extra_percent: f64,
    pub extra_min_floor: f64,
    pub repeat_ayah: u32,
    pub silent_gap_multiplier: f64,
    pub play_basmala: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            extra_seconds: 0.0,
            extra_mode_percent: false,
            extra_percent: 0.3,
            extra_min_floor: 1.0,
            repeat_ayah: 1,
            silent_gap_multiplier: 1.0,
            play_basmala: true,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct AyahDuration {
    pub surah: u16,
    pub ayah: u16,
    pub d_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Cycle {
    pub surah: u16,
    pub ayah: u16,
    pub listen_duration: f64,
    pub silence_duration: f64,
    pub repeat_index: u32,
}

impl Cycle {
    pub fn cycle_duration(&self) -> f64 {
        self.listen_duration + self.silence_duration
    }
}

pub fn silence_duration(d: f64, s: &Settings) -> f64 {
    let extra = if s.extra_mode_percent {
        (d * s.extra_percent).max(s.extra_min_floor)
    } else {
        s.extra_seconds
    };
    s.silent_gap_multiplier * d + extra
}

pub fn build_cycles(durations: &[AyahDuration], settings: &Settings) -> Vec<Cycle> {
    let mut out = Vec::new();
    let repeat = settings.repeat_ayah.max(1);
    for ad in durations {
        for r in 0..repeat {
            out.push(Cycle {
                surah: ad.surah,
                ayah: ad.ayah,
                listen_duration: ad.d_seconds,
                silence_duration: silence_duration(ad.d_seconds, settings),
                repeat_index: r,
            });
        }
    }
    out
}

pub fn total_scheduled_time(cycles: &[Cycle]) -> f64 {
    cycles.iter().map(|c| c.cycle_duration()).sum()
}

pub fn ayah_sequence(surah: u16, from: u16, to: u16) -> Vec<(u16, u16)> {
    let (a, b) = if from <= to { (from, to) } else { (to, from) };
    (a..=b).map(|n| (surah, n)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silence_default() {
        let s = Settings {
            extra_seconds: 2.0,
            silent_gap_multiplier: 0.5,
            ..Default::default()
        };
        // 0.5*2 + 2.0 = 3.0
        assert!((silence_duration(2.0, &s) - 3.0).abs() < 1e-9);
    }

    #[test]
    fn cycle_total() {
        let s = Settings {
            extra_seconds: 2.0,
            silent_gap_multiplier: 0.5,
            ..Default::default()
        };
        // silence(2.0)=3.0 + listen 2.0 = 5.0
        assert!((silence_duration(2.0, &s) + 2.0 - 5.0).abs() < 1e-9);
    }

    #[test]
    fn repeat_equals_ayah_by_default() {
        // Default settings make the repeat (silence) phase equal the reciter:
        // listen == original audio and repeat == same duration.
        let s = Settings::default();
        assert_eq!(silence_duration(2.0, &s), 2.0);
        assert_eq!(silence_duration(10.0, &s), 10.0);
    }

    #[test]
    fn percent_mode_floor() {
        let mut s = Settings::default();
        s.extra_mode_percent = true;
        s.extra_percent = 0.3;
        s.extra_min_floor = 1.0;
        s.silent_gap_multiplier = 1.0;
        // d=2 -> 0.6, floor 1.0 -> 1.0; silence = 1*2 + 1 = 3
        assert!((silence_duration(2.0, &s) - 3.0).abs() < 1e-9);
        // d=10 -> 3.0; silence = 10 + 3 = 13
        assert!((silence_duration(10.0, &s) - 13.0).abs() < 1e-9);
    }

    #[test]
    fn multiplier() {
        let mut s = Settings::default();
        s.silent_gap_multiplier = 1.5;
        s.extra_seconds = 2.0;
        // silence = 1.5*2 + 2 = 5
        assert!((silence_duration(2.0, &s) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn build_cycles_repeat() {
        let s = Settings {
            repeat_ayah: 2,
            extra_seconds: 2.0,
            silent_gap_multiplier: 0.5,
            ..Default::default()
        };
        let durs = vec![AyahDuration {
            surah: 1,
            ayah: 1,
            d_seconds: 4.0,
        }];
        let cycles = build_cycles(&durs, &s);
        assert_eq!(cycles.len(), 2);
        assert_eq!(cycles[0].repeat_index, 0);
        assert_eq!(cycles[1].repeat_index, 1);
        // silence(4)=0.5*4+2=4; cycle = 4 + 4 = 8
        assert!((cycles[0].cycle_duration() - 8.0).abs() < 1e-9);
    }

    #[test]
    fn total_ten_ayahs() {
        let s = Settings {
            extra_seconds: 2.0,
            silent_gap_multiplier: 0.5,
            ..Default::default()
        };
        let durs: Vec<AyahDuration> = (1..=10)
            .map(|i| AyahDuration {
                surah: 2,
                ayah: i,
                d_seconds: 2.5,
            })
            .collect();
        let cycles = build_cycles(&durs, &s);
        let total = total_scheduled_time(&cycles);
        // silence(2.5)=0.5*2.5+2=3.25; cycle=2.5+3.25=5.75; *10 = 57.5
        let expected = 10.0 * (1.5 * 2.5 + 2.0);
        assert!((total - expected).abs() < 1e-9);
    }

    #[test]
    fn sequence() {
        let v = ayah_sequence(2, 3, 5);
        assert_eq!(v, vec![(2, 3), (2, 4), (2, 5)]);
        let v = ayah_sequence(2, 5, 3);
        assert_eq!(v, vec![(2, 3), (2, 4), (2, 5)]);
    }
}
