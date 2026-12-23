//! The app shell: holds the game session and exposes it to the UI. No game rules in here.

use idle_gamedev_core::{session::Session, Action};
use serde_json::Value;
use std::{
    sync::{Mutex, MutexGuard},
    time::{SystemTime, UNIX_EPOCH},
};
use tauri::{Manager, State};

struct Game(Mutex<Session>);
impl Game {
    fn lock(&self) -> MutexGuard<'_, Session> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

#[tauri::command]
fn tick(game: State<Game>, paused: bool) -> Value {
    game.lock().tick(now_ms(), paused)
}
#[tauri::command]
fn act(game: State<Game>, action: Action) -> Value {
    game.lock().act(action, now_ms())
}
#[tauri::command]
fn dismiss_away(game: State<Game>) -> Value {
    game.lock().dismiss_away()
}
#[tauri::command]
fn export_save(game: State<Game>) -> String {
    game.lock().export()
}
#[tauri::command]
fn import_save(game: State<Game>, text: String) -> Value {
    game.lock().import(&text, now_ms())
}
#[tauri::command]
fn reset_game(game: State<Game>) -> Value {
    game.lock().reset(now_ms())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let save = app.path().app_data_dir()?.join("save.json");
            app.manage(Game(Mutex::new(Session::open(save, now_ms()))));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![tick, act, dismiss_away, export_save, import_save, reset_game])
        .run(tauri::generate_context!())
        .expect("error while running Idle GameDev");
}
