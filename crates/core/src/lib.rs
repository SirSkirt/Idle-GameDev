//! Idle GameDev's rules. The UI sends an [`Action`], and draws the JSON from [`view::view`].

pub mod activity;
pub mod balance;
pub mod content;
pub mod engine;
pub mod phone;
pub mod projects;
pub mod reviews;
pub mod session;
pub mod state;
pub mod util;
pub mod view;

use content::*;
use serde::Deserialize;
use state::State;

/// Why an action wasn't possible, in words the player can read.
pub type Denied = String;
pub type Outcome = Result<(), Denied>;

/// Everything the player can do.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Action {
    StartChore { chore: ChoreId },
    Eat { food: FoodId },
    Rest,
    GoToBed,
    Stop,
    AnswerPhone { call: u32 },
    AcceptJob { call: u32 },
    DeclineJob { call: u32 },
    PromiseLater { call: u32 },
    StartPromisedJob { commitment: u32 },
    BuySoftware { software: SoftwareId },
    BuyUpgrade { upgrade: UpgradeId },
    CreateProject { name: String, genre: GenreId, premise: usize, focus: FocusId, scope: ScopeId },
    StartDev { task: Task, minutes: u32 },
    ReleaseGame { project: u32 },
    SetSpeed { speed: u32 },
}

pub fn dispatch(s: &mut State, action: Action) -> Outcome {
    match action {
        Action::StartChore { chore } => activity::start_chore(s, chore),
        Action::Eat { food } => activity::eat(s, food),
        Action::Rest => activity::rest(s),
        Action::GoToBed => activity::go_to_bed(s),
        Action::Stop => activity::stop(s),
        Action::AnswerPhone { call } => phone::answer(s, call),
        Action::AcceptJob { call } => phone::accept_now(s, call),
        Action::DeclineJob { call } => phone::decline(s, call),
        Action::PromiseLater { call } => phone::promise_later(s, call),
        Action::StartPromisedJob { commitment } => phone::start_promised(s, commitment),
        Action::BuySoftware { software } => projects::buy_software(s, software),
        Action::BuyUpgrade { upgrade } => projects::buy_upgrade(s, upgrade),
        Action::CreateProject { name, genre, premise, focus, scope } => {
            projects::create(s, &name, genre, premise, focus, scope)
        }
        Action::StartDev { task, minutes } => activity::start_dev(s, task, minutes),
        Action::ReleaseGame { project } => projects::release(s, project),
        Action::SetSpeed { speed } => {
            if !balance::SPEEDS.contains(&speed) {
                return Err("Unknown speed.".into());
            }
            s.speed = speed;
            Ok(())
        }
    }
}
