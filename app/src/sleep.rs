//! The sleep timer: pause after a set time, fading out over the last few
//! seconds. It counts real time, playing or not, like a phone's timer.

use std::time::{Duration, Instant};

/// How long the fade-out at the end lasts.
pub const FADE: Duration = Duration::from_secs(15);

/// The quick choices, in minutes.
pub const PRESETS: [(u32, &str); 3] = [(15, "15 minutes"), (30, "30 minutes"), (60, "1 hour")];

pub struct SleepTimer {
    pub ends: Instant,
    pub minutes: u32,
    /// The volume has been turned down for the fade, so it needs putting back.
    pub fading: bool,
}

impl SleepTimer {
    pub fn new(minutes: u32) -> SleepTimer {
        SleepTimer { ends: Instant::now() + Duration::from_secs(minutes as u64 * 60), minutes, fading: false }
    }

    pub fn left(&self) -> Duration {
        self.ends.saturating_duration_since(Instant::now())
    }
}

/// How loud to play with `left` to go: full until the fade, then down to 0.
/// Squared, because hearing is logarithmic: a straight line would sound
/// like nothing happens for a while and then a sudden drop at the end.
pub fn fade_factor(left: Duration) -> f64 {
    (left.as_secs_f64() / FADE.as_secs_f64()).clamp(0.0, 1.0).powi(2)
}

/// Minutes from what someone typed: "45", "45m", "1h", "1h30", "1:30" or
/// "1.5h". None for anything else, or for nothing at all.
pub fn parse_minutes(s: &str) -> Option<u32> {
    let s = s.trim().to_lowercase().replace(' ', "");
    let s = s.trim_end_matches("min").trim_end_matches("mins").trim_end_matches('m');
    let minutes = if let Some((h, m)) = s.split_once(':') {
        h.parse::<f64>().ok()? * 60.0 + m.parse::<f64>().ok()?
    } else if let Some((h, m)) = s.split_once('h') {
        h.parse::<f64>().ok()? * 60.0 + if m.is_empty() { 0.0 } else { m.parse::<f64>().ok()? }
    } else {
        s.parse::<f64>().ok()?
    };
    let minutes = minutes.round();
    (1.0..=24.0 * 60.0).contains(&minutes).then_some(minutes as u32)
}

/// "12:34", or "1:02:03" past an hour.
pub fn format_left(d: Duration) -> String {
    let s = d.as_secs_f64().ceil() as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_times() {
        assert_eq!(parse_minutes("45"), Some(45));
        assert_eq!(parse_minutes(" 45 min "), Some(45));
        assert_eq!(parse_minutes("45m"), Some(45));
        assert_eq!(parse_minutes("1h"), Some(60));
        assert_eq!(parse_minutes("1h30"), Some(90));
        assert_eq!(parse_minutes("1h30m"), Some(90));
        assert_eq!(parse_minutes("1:30"), Some(90));
        assert_eq!(parse_minutes("1.5h"), Some(90));
        assert_eq!(parse_minutes(""), None);
        assert_eq!(parse_minutes("0"), None);
        assert_eq!(parse_minutes("soon"), None);
        assert_eq!(parse_minutes("-5"), None);
    }

    #[test]
    fn fades_over_the_last_seconds() {
        assert_eq!(fade_factor(Duration::from_secs(60)), 1.0);
        assert_eq!(fade_factor(FADE), 1.0);
        assert!((fade_factor(FADE / 2) - 0.25).abs() < 1e-9);
        assert!(fade_factor(FADE / 4) < fade_factor(FADE / 2));
        assert_eq!(fade_factor(Duration::ZERO), 0.0);
    }

    #[test]
    fn time_left() {
        assert_eq!(format_left(Duration::from_secs(754)), "12:34");
        assert_eq!(format_left(Duration::from_millis(59_200)), "1:00");
        assert_eq!(format_left(Duration::from_secs(3723)), "1:02:03");
    }
}
