# Idle GameDev

A mobile idle game, life sim and game dev tycoon. You start with $5, a chores list and a dream. Built with [Tauri 2](https://tauri.app): Rust runs the game, JavaScript draws it.

## Play it on Android

1. On your phone, open the [**dev release**](https://github.com/SirSkirt/Idle-GameDev/releases/tag/dev) and download `idle-gamedev-dev.apk`.
2. Open it, and allow installs from your browser when Android asks.

Every push to `main` or a `claude/**` branch runs the tests, builds a new APK and replaces that download. Installing a newer one keeps your save. It needs a 64-bit ARM phone.

**Settings > Game speed > Testing** runs everything 30 times faster.

## Run it on a computer

| What | Command | Needs |
| --- | --- | --- |
| Play in a browser | `cargo run`, then open <http://localhost:8080> | Rust |
| Same, from a phone on your Wi-Fi | `cargo run -- --lan`, then open `http://<computer's IP>:8080` | Rust |
| Tests | `cargo test` | Rust |
| Desktop app | `npm ci`, then `npm run tauri dev` | Rust, Node, [Tauri's prerequisites](https://tauri.app/start/prerequisites/) |
| Android app over USB | `npm ci`, `npm run tauri android init`, then `npm run tauri android dev` | The above plus Android Studio and its NDK |

The browser version uses the same Rust rules and the same UI. It keeps its own save in `target/dev-save.json`, and it's a development tool, not something to put on the internet.

## How it fits together

```
crates/core        The game. Rules, time, saves. No Tauri, no screens.
  balance.rs         tuning numbers
  content.rs         chores, food, neighbors, jobs, genres, scopes...
  state.rs           the whole game as one struct, which is also the save file
  activity.rs        the one-main-activity system
  engine.rs          the clock and timed events
  phone.rs, projects.rs, reviews.rs
  view.rs            state -> JSON for the UI, including costs, forecasts and "why not"
  session.rs         a running game plus its save file
crates/devserver   Browser version for development
src-tauri          App shell: passes commands between the UI and the core
ui                 Visuals only. Plain JS modules, no build step
```

The UI sends an action such as `{ "type": "startChore", "chore": "dishes" }` and gets back everything it needs to draw. It never works out a rule itself.

**Adding a chore, food, job or genre:** add it in `content.rs`. It shows up in the menus by itself. A new `Pose` also needs art in `ui/scene.js`.

**Changing the save format:** bump `SAVE_VERSION` and upgrade old saves in `session::parse`. Add a save from the old version to `crates/core/tests/saves` so the upgrade is tested. The game copies an old save to `save.v<number>-backup.json` before converting it.

## Design decisions

- **The clock runs while the game is open**, even when you're idle. Menus pause it unless you're busy. One second is one game minute, and sleep runs 8 times faster.
- **Away from the game**, whatever you started finishes at normal speed. Then one real hour is 4 game hours, for up to 2 game days. The character does chores, eats oatmeal and sleeps, but never spends money, takes jobs or starts development.
- **Chore pay still needs the whole list done.** If any chore that day was done automatically, the day pays $10 instead of $20.
- **Promises wait while you're away.** Overdue ones get a new deadline when you come back.
- **Going to bed ends the day**, at any hour. You wake at 7 AM, or six hours later if you were up late. After midnight you can only eat or sleep, and you nod off at 2 AM.
- **Stopping early keeps your progress** and only costs the energy used. You can't stop jobs, meals or sleep.
- **Junk-food crashes aren't random.** The risk is on screen, and the kitchen warns you before the bite that does it.
- **You can't get stuck.** Oatmeal, resting and sleep are always free.
- **Calls** ring while you're home doing something. Miss one, or leave the app, and it's a voicemail until 8 PM.
- **"Later" means 6 PM tomorrow.** A broken promise costs 1 of 3 trust. Below 2, nobody accepts "later".
- **No wrong game designs.** Each choice says what it does. Quality has diminishing returns and a ceiling that rises with developer level.
- **Experience** comes from hours worked (10 XP each) and, more so, from releasing games: up to 100, 200 or 350 XP by scope, times the score out of 100.
- **Every bug costs points:** 2.5 each for the first 14, then half a point each, with no maximum.
- **Money follows fame.** Opening day depends on popularity, recent scores and reputation, because nobody has played the game yet. For the rest of the week, the game's own score decides how fast sales fade.

## Placeholders

- All art and animation. There's no sound.
- Neighbors only want their lawns mown.
- Projects are always private. The announcement field exists but does nothing yet.

What comes next is in [docs/ROADMAP.md](docs/ROADMAP.md).

## Room left for the studio

- Projects are a list, and work is done by a `Worker` with their own speed and skill ceiling. Employees can be more workers.
- Salaries, rent and release dates can be added as events in `engine.rs`.

## Dev signing key

`android/dev.keystore` is public on purpose. It only lets dev builds update each other. Anyone could sign an APK with it, so only install dev builds from this repository's releases. A store release needs its own private key, kept in GitHub secrets, and an app ID without `.dev`.
