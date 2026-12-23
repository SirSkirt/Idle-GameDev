//! The whole game is one serializable struct: this is also the save format.

use crate::{balance::*, content::*, util::*};
use serde::{Deserialize, Serialize};

pub const SAVE_VERSION: u32 = 3;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub version: u32,
    pub rng: u32,
    pub next_id: u32,
    /// Real-world milliseconds the simulation is caught up to.
    pub last_real: f64,
    pub speed: u32,
    /// In-game minutes since midnight of day 1.
    pub t: f64,
    pub money: i64,
    pub energy: f64,
    pub hunger: f64,
    pub crash_risk: f64,
    pub effects: Vec<PendingDrop>,
    pub activity: Option<Activity>,
    pub day: Day,
    pub calls: Vec<Call>,
    pub commitments: Vec<Commitment>,
    pub goodwill: u32,
    pub software: Vec<SoftwareId>,
    /// A list, so several projects can be in progress at once later on.
    pub projects: Vec<Project>,
    pub current_project: Option<u32>,
    pub dev_minutes: f64,
    pub xp: f64,
    pub upgrades: Vec<UpgradeId>,
    pub popularity: i64,
    pub reputation: i64,
    pub log: Vec<LogEntry>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Day {
    pub number: u32,
    pub chores: Vec<ChoreEntry>,
    pub chores_started: bool,
    pub chores_paid: bool,
    /// Some of today's chores were done automatically while the player was away.
    pub auto_chores: bool,
    pub call_at: Option<f64>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChoreEntry {
    pub id: ChoreId,
    pub progress: f64,
    pub done: bool,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingDrop {
    pub at: f64,
    pub energy: f64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Activity {
    pub kind: Kind,
    pub label: String,
    pub pose: Pose,
    pub elapsed: f64,
    pub duration: f64,
    /// Total energy change, spread evenly over the duration.
    pub energy: f64,
}
/// The one main activity the character is doing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Kind {
    Chore { id: ChoreId },
    Job { neighbor: NeighborId, pay: i64 },
    Eat { food: FoodId },
    Rest,
    Sleep { crash: bool },
    Dev { project: u32, task: Task, worker: Worker },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CallStatus { Ringing, Answered, Voicemail }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Call {
    pub id: u32,
    pub job: JobId,
    pub neighbor: NeighborId,
    pub status: CallStatus,
    pub ring_ends_at: f64,
    pub expires_at: f64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Commitment {
    pub id: u32,
    pub job: JobId,
    pub neighbor: NeighborId,
    pub deadline: f64,
}

/// Someone who works on projects. Today that's only the player; employees can be more of these.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Worker {
    pub ceiling: f64,
    pub speed: f64,
    /// Multiplies how many new bugs their work adds.
    pub new_bugs: f64,
    /// Multiplies how fast their testing clears bugs.
    pub testing: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub id: u32,
    pub name: String,
    pub genre: GenreId,
    pub premise: usize,
    pub focus: FocusId,
    pub scope: ScopeId,
    pub announcement: Announcement,
    pub quality: PerArea,
    pub bugs: f64,
    pub hours: f64,
    /// Set once the game is out.
    pub release: Option<Release>,
}
/// Planned: announced, release window, release date.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Announcement { Private }

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Release {
    pub day: u32,
    pub score: i64,
    pub bug_penalty: i64,
    /// Sold and earned so far.
    pub sales: i64,
    pub money: i64,
    /// Copies that will sell on each coming day, settled at launch.
    pub coming_sales: Vec<i64>,
    pub next_sales_at: f64,
    pub popularity: i64,
    pub reputation: i64,
    pub xp: i64,
    pub reviews: Vec<Review>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Review {
    pub name: String,
    pub stars: i64,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Tone {
    Info,
    Good,
    Bad,
    /// Everyday life. Left out of the "while you were away" list.
    Routine,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogEntry {
    pub id: u32,
    pub tone: Tone,
    pub text: String,
}

impl State {
    pub fn new(now_ms: f64, seed: u32) -> Self {
        State {
            version: SAVE_VERSION,
            rng: seed,
            next_id: 0,
            last_real: now_ms,
            speed: 1,
            t: START_TIME,
            money: START_MONEY,
            energy: START_ENERGY,
            hunger: START_HUNGER,
            crash_risk: 0.0,
            effects: vec![],
            activity: None,
            // Day 1 always gets a call, during the chores, so new players meet the phone early.
            day: new_day(1, FIRST_DAY_CHORES.to_vec(), Some(START_TIME + FIRST_CALL_AFTER)),
            calls: vec![],
            commitments: vec![],
            goodwill: GOODWILL_MAX,
            software: vec![],
            projects: vec![],
            current_project: None,
            dev_minutes: 0.0,
            xp: 0.0,
            upgrades: vec![],
            popularity: 0,
            reputation: 0,
            log: vec![],
        }
    }

    pub fn past_midnight(&self) -> bool {
        self.t >= f64::from(self.day.number) * DAY
    }
    /// A time of day (minutes after midnight) on the day the player is living.
    pub fn today_at(&self, minutes: f64) -> f64 {
        f64::from(self.day.number - 1) * DAY + minutes
    }
    /// Energy something would cost right now, given how hungry the character is.
    pub fn energy_cost(&self, base: f64) -> i64 {
        (base * hunger_level(self.hunger).1 - 1e-9).ceil() as i64
    }
}

/// (name, energy cost multiplier)
pub fn hunger_level(hunger: f64) -> (&'static str, f64) {
    let (_, name, cost) = HUNGER_LEVELS.iter().find(|l| hunger >= l.0).unwrap_or(&HUNGER_LEVELS[3]);
    (name, *cost)
}

fn new_day(number: u32, chores: Vec<ChoreId>, call_at: Option<f64>) -> Day {
    let chores = chores.into_iter().map(|id| ChoreEntry { id, progress: 0.0, done: false }).collect();
    Day { number, chores, chores_started: false, chores_paid: false, auto_chores: false, call_at }
}

impl Day {
    pub fn chores_reward(&self) -> i64 {
        if self.auto_chores { CHORES_REWARD_AUTO } else { CHORES_REWARD }
    }
}

/// Waking up: a fresh chores list and a new phone schedule.
pub fn start_next_day(s: &mut State) {
    let mut pool = ChoreId::ALL.to_vec();
    let mut chores = vec![];
    while chores.len() < CHORES_PER_DAY && !pool.is_empty() {
        let i = (random(s) * pool.len() as f64) as usize;
        chores.push(pool.remove(i));
    }
    let chance = if s.goodwill == 0 { CALL_CHANCE / 2.0 } else { CALL_CHANCE };
    let (roll, moment) = (random(s), random(s));
    let call_at = (roll < chance).then(|| s.t + CALL_WINDOW.0 + moment * (CALL_WINDOW.1 - CALL_WINDOW.0));
    s.day = new_day((s.t / DAY) as u32 + 1, chores, call_at);
    let n = s.day.number;
    log(s, Tone::Routine, format!("Woke up. It’s day {n}."));
}
