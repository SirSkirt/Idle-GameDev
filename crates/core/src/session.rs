//! A running game plus its save file. Both the Tauri app and the dev server use this.

use crate::{balance::*, content::ScopeId, dispatch, engine, projects, state::*, util::{duration, lower_first}, view, Action};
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
    away_minutes: f64,
    /// The UI has a menu open.
    paused: bool,
}

impl Session {
    /// Load the save, or start fresh. An unreadable save is set aside, never overwritten.
    pub fn open(path: impl Into<PathBuf>, now_ms: f64) -> Self {
        let path = path.into();
        let mut save_error = None;
        let state = match fs::read_to_string(&path) {
            Ok(text) => {
                // Keep a copy of a save from an older version before it's converted and overwritten.
                if let Some(old) = version(&text).filter(|&v| v < u64::from(SAVE_VERSION)) {
                    let _ = fs::write(path.with_extension(format!("v{old}-backup.json")), &text);
                }
                parse(&text).unwrap_or_else(|e| {
                let aside = path.with_extension(format!("unreadable-{now_ms:.0}.json"));
                save_error = Some(match fs::rename(&path, &aside) {
                    Ok(()) => format!("Your save couldn’t be read ({e}), so this is a new game. The old file was kept."),
                    Err(_) => format!("Your save couldn’t be read ({e})."),
                });
                fresh(now_ms)
            })
            }
            Err(_) => fresh(now_ms),
        };
        Session { state, path, saved_at: 0.0, save_error, away: vec![], away_minutes: 0.0, paused: false }
    }

    /// Catch up to now and return what the UI should draw.
    pub fn tick(&mut self, now_ms: f64, paused: bool) -> Value {
        self.paused = paused;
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
        self.forget_away();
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
        self.forget_away();
        self.save_error = None;
        self.save(now_ms);
    }
    fn last_log(&self) -> u32 {
        self.state.log.last().map_or(0, |l| l.id)
    }
    fn sync(&mut self, now_ms: f64) {
        let seen = self.last_log();
        if let Some(minutes) = engine::sync_to(&mut self.state, now_ms, self.paused) {
            self.away_minutes += minutes;
            self.away.extend(self.state.log.iter().filter(|l| l.id > seen && l.tone != Tone::Routine).cloned());
        }
    }
    fn forget_away(&mut self) {
        self.away.clear();
        self.away_minutes = 0.0;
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
        // Worth a summary if something happened, or if a good part of a day went by.
        let show = !self.away.is_empty() || self.away_minutes >= 60.0;
        v["away"] = if show { json!({ "passed": duration(self.away_minutes), "lines": self.away }) } else { Value::Null };
        v["saveError"] = json!(self.save_error);
        v
    }
}

fn version(text: &str) -> Option<u64> {
    serde_json::from_str::<Value>(text).ok()?["version"].as_u64()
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

/// v1 -> v2: levels used to be hours worked / 10, up to 6. Now they come from XP, which releases
/// also give. Players get XP for past hours and releases, and never less than their old level needs.
fn upgrade_v1(json: &mut Value) {
    let hours = json["dev_minutes"].as_f64().unwrap_or(0.0) / 60.0;
    let old_level = (1 + (hours / 10.0) as usize).min(6);
    let floor = if old_level > 1 { LEVEL_XP[old_level - 2] } else { 0.0 };
    let mut xp = (hours * XP_PER_HOUR).max(floor);
    for p in json["projects"].as_array_mut().into_iter().flatten() {
        let Ok(scope) = serde_json::from_value::<ScopeId>(p["scope"].clone()) else { continue };
        if p["release"].is_object() {
            let earned = projects::release_xp(scope, p["release"]["score"].as_f64().unwrap_or(0.0));
            p["release"]["xp"] = json!(earned);
            xp += earned as f64;
        }
    }
    json["xp"] = json!(xp);
    json["upgrades"] = json!([]);
    // A development session that was running carries its worker with it.
    if json["activity"]["kind"]["worker"].is_object() {
        json["activity"]["kind"]["worker"]["new_bugs"] = json!(1.0);
        json["activity"]["kind"]["worker"]["testing"] = json!(1.0);
    }
    json["version"] = json!(2);
}

/// v2 -> v3: sales are spread over a week. Games already out have sold all their copies.
fn upgrade_v2(json: &mut Value) {
    json["day"]["auto_chores"] = json!(false);
    for p in json["projects"].as_array_mut().into_iter().flatten() {
        if p["release"].is_object() {
            p["release"]["coming_sales"] = json!([]);
            p["release"]["next_sales_at"] = json!(0.0);
        }
    }
    json["version"] = json!(3);
}

/// Read a save. When the format changes, bump SAVE_VERSION and upgrade the JSON here, step by step,
/// before it's turned into a State.
pub fn parse(text: &str) -> Result<State, String> {
    let mut json: Value = serde_json::from_str(text.trim()).map_err(|_| "That isn’t a save")?;
    match json["version"].as_u64() {
        None => return Err("That isn’t an Idle GameDev save".into()),
        Some(v) if v > u64::from(SAVE_VERSION) => return Err("That save is from a newer version of the game".into()),
        Some(_) => {}
    }
    if json["version"] == 1 {
        upgrade_v1(&mut json);
    }
    if json["version"] == 2 {
        upgrade_v2(&mut json);
    }
    let s: State = serde_json::from_value(json).map_err(|_| "That save is damaged")?;
    let ok = s.day.number >= 1
        && s.speed > 0
        && s.projects.iter().all(|p| p.premise < 3)
        && s.activity.as_ref().is_none_or(|a| a.duration > 0.0);
    if ok { Ok(s) } else { Err("That save is damaged".into()) }
}
