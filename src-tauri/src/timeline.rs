//! Pure timeline math: silence-gap computation and ayah-range expansion.
//! No I/O, fully unit-testable.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Settings {
    pub extra_seconds: f64,
    pub extra_mode_percent: bool,
    pub extra_percent: f64,
    pub extra_min_floor: f64,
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
            silent_gap_multiplier: 1.0,
            play_basmala: true,
        }
    }
}

/// Silence gap (seconds) for an ayah of speech duration `d`.
///
/// `silence = silent_gap_multiplier * d + extra`, where `extra` is either a fixed
/// number of seconds or a percentage of `d` with a floor.
pub fn silence_duration(d: f64, s: &Settings) -> f64 {
    let extra = if s.extra_mode_percent {
        (d * s.extra_percent).max(s.extra_min_floor)
    } else {
        s.extra_seconds
    };
    s.silent_gap_multiplier * d + extra
}

/// Inclusive ayah range, normalized so order does not matter.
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
    fn repeat_equals_ayah_by_default() {
        // Default settings make the repeat (silence) phase equal the reciter:
        // listen == original audio and repeat == same duration.
        let s = Settings::default();
        assert_eq!(silence_duration(2.0, &s), 2.0);
        assert_eq!(silence_duration(10.0, &s), 10.0);
    }

    #[test]
    fn percent_mode_floor() {
        let s = Settings {
            extra_mode_percent: true,
            extra_percent: 0.3,
            extra_min_floor: 1.0,
            silent_gap_multiplier: 1.0,
            ..Default::default()
        };
        // d=2 -> 0.6, floor 1.0 -> 1.0; silence = 1*2 + 1 = 3
        assert!((silence_duration(2.0, &s) - 3.0).abs() < 1e-9);
        // d=10 -> 3.0; silence = 10 + 3 = 13
        assert!((silence_duration(10.0, &s) - 13.0).abs() < 1e-9);
    }

    #[test]
    fn percent_mode_disabled_uses_fixed_extra() {
        // When percent mode is off, extra_percent/floor must be ignored and the
        // fixed extra_seconds used instead (the mode the UI toggle switches).
        let s = Settings {
            extra_mode_percent: false,
            extra_seconds: 2.0,
            extra_percent: 0.9,
            extra_min_floor: 5.0,
            silent_gap_multiplier: 1.0,
            ..Default::default()
        };
        // silence = 1*4 + 2 = 6 (percent fields ignored)
        assert!((silence_duration(4.0, &s) - 6.0).abs() < 1e-9);
    }

    #[test]
    fn percent_mode_floor_dominates_small_ayah() {
        let s = Settings {
            extra_mode_percent: true,
            extra_percent: 0.2,
            extra_min_floor: 1.5,
            silent_gap_multiplier: 0.5,
            ..Default::default()
        };
        // d=2 -> 0.4, floor 1.5 -> 1.5; silence = 0.5*2 + 1.5 = 2.5
        assert!((silence_duration(2.0, &s) - 2.5).abs() < 1e-9);
    }

    #[test]
    fn multiplier() {
        let s = Settings {
            silent_gap_multiplier: 1.5,
            extra_seconds: 2.0,
            ..Default::default()
        };
        // silence = 1.5*2 + 2 = 5
        assert!((silence_duration(2.0, &s) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn sequence() {
        let v = ayah_sequence(2, 3, 5);
        assert_eq!(v, vec![(2, 3), (2, 4), (2, 5)]);
        let v = ayah_sequence(2, 5, 3);
        assert_eq!(v, vec![(2, 3), (2, 4), (2, 5)]);
    }
}
