//! A running game plus its save file. Both the Tauri app and the dev server use this.

use crate::{dispatch, engine, state::*, util::lower_first, view, Action};
use serde_json::{json, Value};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const SAVE_EVERY_MS: f64 = 5000.0;

pub struct Session {
    state: State,
    path: PathBuf,
    saved_at: f64,
    save_error: Option<String>,
    /// "While you were away" lines, until the player dismisses them.
    away: Vec<LogEntry>,
}

impl Session {
    /// Load the save, or start fresh. An unreadable save is set aside, never overwritten.
    pub fn open(path: impl Into<PathBuf>, now_ms: f64) -> Self {
        let path = path.into();
        let mut save_error = None;
        let state = match fs::read_to_string(&path) {
            Ok(text) => parse(&text).unwrap_or_else(|e| {
                let aside = path.with_extension(format!("unreadable-{now_ms:.0}.json"));
                save_error = Some(match fs::rename(&path, &aside) {
                    Ok(()) => format!("Your save couldn’t be read ({e}), so this is a new game. The old file was kept."),
                    Err(_) => format!("Your save couldn’t be read ({e})."),
                });
                fresh(now_ms)
            }),
            Err(_) => fresh(now_ms),
        };
        Session { state, path, saved_at: 0.0, save_error, away: vec![] }
    }

    /// Catch up to now and return what the UI should draw.
    pub fn tick(&mut self, now_ms: f64) -> Value {
        self.sync(now_ms);
        if (now_ms - self.saved_at).abs() >= SAVE_EVERY_MS {
            self.save(now_ms);
        }
        self.view(None)
    }

    pub fn act(&mut self, action: Action, now_ms: f64) -> Value {
        self.sync(now_ms);
        let before = self.last_log();
        let error = dispatch(&mut self.state, action).err();
        self.save(now_ms);
        let mut v = self.view(error);
        // Log entries after this one are the player's own doing, so the UI needn't announce them.
        v["ownFrom"] = json!(before);
        v
    }

    pub fn dismiss_away(&mut self) -> Value {
        self.away.clear();
        self.view(None)
    }
    pub fn export(&self) -> String {
        serde_json::to_string(&self.state).unwrap_or_default()
    }
    pub fn import(&mut self, text: &str, now_ms: f64) -> Value {
        match parse(text) {
            Ok(state) => {
                self.replace(state, now_ms);
                self.view(None)
            }
            Err(e) => self.view(Some(format!("Couldn’t load that: {}.", lower_first(&e)))),
        }
    }
    pub fn reset(&mut self, now_ms: f64) -> Value {
        self.replace(fresh(now_ms), now_ms);
        self.view(None)
    }
    /// Testing aid: pretend this much real time went by.
    pub fn pretend_elapsed(&mut self, seconds: f64) {
        self.state.last_real -= seconds * 1000.0;
    }

    fn replace(&mut self, state: State, now_ms: f64) {
        self.state = state;
        self.away.clear();
        self.save_error = None;
        self.save(now_ms);
    }
    fn last_log(&self) -> u32 {
        self.state.log.last().map_or(0, |l| l.id)
    }
    fn sync(&mut self, now_ms: f64) {
        let seen = self.last_log();
        if engine::sync_to(&mut self.state, now_ms) {
            self.away.extend(self.state.log.iter().filter(|l| l.id > seen).cloned());
        }
    }
    fn save(&mut self, now_ms: f64) {
        self.saved_at = now_ms;
        match write_atomically(&self.path, &self.export()) {
            Ok(()) => {}
            Err(e) => self.save_error = Some(format!("Progress isn’t being saved: {e}.")),
        }
    }
    fn view(&self, error: Option<String>) -> Value {
        let mut v = view::view(&self.state);
        v["error"] = json!(error);
        v["away"] = json!(self.away);
        v["saveError"] = json!(self.save_error);
        v
    }
}

fn fresh(now_ms: f64) -> State {
    State::new(now_ms, now_ms as u64 as u32)
}

/// Write a temporary file, then swap it in, so dying mid-save can't corrupt the real one.
fn write_atomically(path: &Path, text: &str) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

/// Read a save. When the format changes, bump SAVE_VERSION and upgrade the JSON here, step by step,
/// before it's turned into a State.
pub fn parse(text: &str) -> Result<State, String> {
    let json: Value = serde_json::from_str(text.trim()).map_err(|_| "That isn’t a save")?;
    match json["version"].as_u64() {
        None => return Err("That isn’t an Idle GameDev save".into()),
        Some(v) if v > u64::from(SAVE_VERSION) => return Err("That save is from a newer version of the game".into()),
        Some(_) => {}
    }
    let s: State = serde_json::from_value(json).map_err(|_| "That save is damaged")?;
    let ok = s.day.number >= 1
        && s.speed > 0
        && s.projects.iter().all(|p| p.premise < 3)
        && s.activity.as_ref().is_none_or(|a| a.duration > 0.0);
    if ok { Ok(s) } else { Err("That save is damaged".into()) }
}
