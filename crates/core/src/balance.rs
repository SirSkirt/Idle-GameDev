//! Tuning numbers that aren't tied to one specific item (those are in `content.rs`).
//! Times are in-game minutes unless the name says otherwise.

pub const START_TIME: f64 = 7.0 * 60.0;
pub const START_MONEY: i64 = 5;
pub const START_ENERGY: f64 = 80.0;
pub const START_HUNGER: f64 = 30.0;

/// Game minutes per real second, awake. Everything else is relative to this.
pub const AWAKE_RATE: f64 = 1.0;
pub const SLEEP_RATE: f64 = 8.0;
/// Speed multipliers offered in settings. The faster ones are for testing.
pub const SPEEDS: [u32; 3] = [1, 5, 30];
/// A gap this long (real seconds) between ticks means the player was away.
pub const AWAY_SECONDS: f64 = 10.0;

/// Once a started activity ends, a closed app passes this many game minutes per real second
/// (4 game hours per real hour), for at most AWAY_MAX_MINUTES.
pub const AWAY_RATE: f64 = 4.0 / 60.0;
pub const AWAY_MAX_MINUTES: f64 = 2.0 * 24.0 * 60.0;
/// While away, the character eats once this hungry and goes to bed at this time.
pub const AUTO_EAT_AT: f64 = 60.0;
pub const AUTO_BED_AT: f64 = 22.0 * 60.0;
/// Left idle with the app open, they nod off at 2 AM.
pub const NOD_OFF_AT: f64 = 26.0 * 60.0;

pub const WAKE_AT: f64 = 7.0 * 60.0;
pub const MIN_SLEEP: f64 = 6.0 * 60.0;
pub const WAKE_ENERGY: f64 = 100.0;
/// If you go to bed Hungry or worse.
pub const WAKE_ENERGY_HUNGRY: f64 = 75.0;

pub const HUNGER_PER_HOUR_AWAKE: f64 = 4.0;
pub const HUNGER_PER_HOUR_ASLEEP: f64 = 1.5;
/// (hunger at or above, name, energy cost multiplier). First match wins.
pub const HUNGER_LEVELS: [(f64, &str, f64); 4] =
    [(85.0, "Starving", 1.5), (60.0, "Hungry", 1.2), (30.0, "Peckish", 1.0), (0.0, "Full", 1.0)];

pub const REST_MINUTES: f64 = 60.0;
pub const REST_ENERGY: f64 = 12.0;
/// Resting can't take you past this. Sleep can.
pub const REST_ENERGY_CAP: f64 = 60.0;

pub const CRASH_LIMIT: f64 = 100.0;
pub const CRASH_DECAY_PER_HOUR_AWAKE: f64 = 3.0;
pub const CRASH_DECAY_PER_HOUR_ASLEEP: f64 = 5.0;
pub const CRASH_WAKE_ENERGY: f64 = 15.0;
pub const CRASH_EXTRA_HUNGER: f64 = 25.0;
pub const CRASH_RISK_AFTER: f64 = 40.0;

pub const CHORES_PER_DAY: usize = 4;
pub const CHORES_REWARD: i64 = 20;
/// Pay for a day when some of the chores were done automatically.
pub const CHORES_REWARD_AUTO: i64 = 10;

pub const CALL_CHANCE: f64 = 0.7;
pub const FIRST_CALL_AFTER: f64 = 35.0;
/// Calls come this long after waking up.
pub const CALL_WINDOW: (f64, f64) = (30.0, 200.0);
pub const RING_MINUTES: f64 = 25.0;
/// Voicemail offers last until 8 PM the same day.
pub const OFFER_EXPIRES_AT: f64 = 20.0 * 60.0;
/// "Later" means before 6 PM tomorrow.
pub const LATER_DEADLINE_AT: f64 = 18.0 * 60.0;
pub const GOODWILL_MAX: u32 = 3;
pub const GOODWILL_FOR_LATER: u32 = 2;

pub const DEV_ENERGY_PER_HOUR: f64 = 8.0;
pub const DEV_SESSIONS: [u32; 3] = [60, 120, 240];
pub const XP_PER_HOUR: f64 = 10.0;
/// Total XP needed for level 2, 3, 4... The list's length sets the highest level.
pub const LEVEL_XP: [f64; 9] = [100.0, 250.0, 450.0, 700.0, 1000.0, 1400.0, 1900.0, 2500.0, 3200.0];
/// The best an area can get at developer level 1.
pub const DEV_BASE_CEILING: f64 = 80.0;
/// Stops mattering at level 6, when the ceiling reaches 100.
pub const DEV_CEILING_PER_LEVEL: f64 = 4.0;
/// From here on, each level means fewer new bugs instead of a higher ceiling.
pub const CAREFUL_FROM_LEVEL: u32 = 7;
pub const FEWER_BUGS_PER_LEVEL: f64 = 0.1;
pub const DEV_SPEED_PER_LEVEL: f64 = 0.06;
pub const FOCUS_SPEED_BONUS: f64 = 1.25;
/// Share of bugs cleared per hour of testing (exponential).
pub const TESTING_RATE: f64 = 0.5;
pub const MIN_TO_RELEASE: f64 = 15.0;
/// Head start a premise gives its area.
pub const PREMISE_BONUS: f64 = 8.0;

/// Strangers who'd look at anyone's game, plus the people popularity brings.
pub const BASE_AUDIENCE: f64 = 30.0;
pub const AUDIENCE_PER_POPULARITY: f64 = 1.5;
/// Trust = 1 + track record + reputation, within these limits. It multiplies all sales.
pub const TRUST_LIMITS: (f64, f64) = (0.3, 1.8);
/// The track record is the average of this many recent scores...
pub const RECORD_GAMES: usize = 5;
/// ...mixed with this many imaginary average games, so one hit isn't a track record yet.
pub const RECORD_DOUBT: f64 = 2.0;
pub const RECORD_AVERAGE: f64 = 50.0;
pub const RECORD_WEIGHT: f64 = 0.7;
pub const REPUTATION_WEIGHT: f64 = 0.5;
/// Share of the audience that buys on opening day, before anyone knows if it's good.
pub const OPENING_SHARE: f64 = 0.25;
pub const SALES_DAYS: usize = 7;
/// Each day keeps this share of the day before: worst game, best game.
pub const WORD_OF_MOUTH: (f64, f64) = (0.15, 0.95);
/// Below this score a game costs you popularity.
pub const BAD_SCORE: f64 = 40.0;
pub const BAD_GAME_POPULARITY_LOSS: f64 = 0.06;
/// Sales land within this share of the forecast.
pub const LUCK: f64 = 0.08;
/// Points lost per bug, up to `MANY_BUGS`. Each one after that costs less, but always something.
pub const BUG_PENALTY: f64 = 2.5;
pub const MANY_BUGS: f64 = 14.0;
pub const BUG_PENALTY_BEYOND: f64 = 0.5;
