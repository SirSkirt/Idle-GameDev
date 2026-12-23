use crate::state::{LogEntry, State, Tone};

pub const DAY: f64 = 1440.0;

pub fn clamp100(v: f64) -> f64 {
    v.clamp(0.0, 100.0)
}

/// Seeded random number in 0..1. The seed lives in the save, so a save always plays out the same way.
pub fn random(s: &mut State) -> f64 {
    s.rng = s.rng.wrapping_add(0x6d2b_79f5);
    let mut x = (s.rng ^ (s.rng >> 15)).wrapping_mul(1 | s.rng);
    x ^= x.wrapping_add((x ^ (x >> 7)).wrapping_mul(61 | x));
    f64::from(x ^ (x >> 14)) / 4_294_967_296.0
}
pub fn pick<T: Copy>(s: &mut State, list: &[T]) -> T {
    list[(random(s) * list.len() as f64) as usize]
}
pub fn new_id(s: &mut State) -> u32 {
    s.next_id += 1;
    s.next_id
}

/// Record something that happened. The UI shows these as toasts and as "while you were away".
pub fn log(s: &mut State, tone: Tone, text: impl Into<String>) {
    let id = new_id(s);
    s.log.push(LogEntry { id, tone, text: text.into() });
    if s.log.len() > 60 {
        s.log.remove(0);
    }
}

pub fn clock(t: f64) -> String {
    let m = (t + 1e-6) as u64 % 1440;
    let h = m / 60;
    format!("{}:{:02} {}", if h % 12 == 0 { 12 } else { h % 12 }, m % 60, if h < 12 { "AM" } else { "PM" })
}
pub fn duration(minutes: f64) -> String {
    let m = (minutes - 1e-6).ceil().max(0.0) as u64;
    match (m / 60, m % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}
/// "tomorrow at 6:00 PM", from the point of view of the day the player is living.
pub fn when(s: &State, t: f64) -> String {
    match (t / DAY) as i64 - (i64::from(s.day.number) - 1) {
        i64::MIN..=0 => format!("today at {}", clock(t)),
        1 => format!("tomorrow at {}", clock(t)),
        n => format!("in {n} days at {}", clock(t)),
    }
}
pub fn lower_first(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |c| c.to_lowercase().chain(chars).collect())
}
