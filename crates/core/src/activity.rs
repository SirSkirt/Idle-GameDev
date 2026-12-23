//! One main activity at a time: starting, stepping, stopping and finishing them.

use crate::{balance::*, content::*, projects, state::*, util::*, Denied, Outcome};

impl Kind {
    /// Game minutes per real second, before the speed setting.
    pub fn rate(&self) -> f64 {
        if self.asleep() { SLEEP_RATE } else { AWAKE_RATE }
    }
    pub fn asleep(&self) -> bool {
        matches!(self, Kind::Sleep { .. })
    }
    /// Can be stopped early (keeping what's done so far). The phone also only rings during these.
    pub fn interruptible(&self) -> bool {
        matches!(self, Kind::Chore { .. } | Kind::Rest | Kind::Dev { .. })
    }
}

fn begin(s: &mut State, kind: Kind, label: String, pose: Pose, duration: f64, energy: f64) {
    s.activity = Some(Activity { kind, label, pose, elapsed: 0.0, duration, energy });
}

/// Let time pass, doing whatever the character is doing (maybe nothing). Rates are constant, so one
/// big step equals many small ones.
pub fn step(s: &mut State, minutes: f64) {
    let hours = minutes / 60.0;
    let Some(a) = s.activity.as_mut() else {
        s.t += minutes;
        s.hunger = clamp100(s.hunger + HUNGER_PER_HOUR_AWAKE * hours);
        s.crash_risk = clamp100(s.crash_risk - CRASH_DECAY_PER_HOUR_AWAKE * hours);
        return;
    };
    a.elapsed += minutes;
    let (hunger, decay) = if a.kind.asleep() {
        (HUNGER_PER_HOUR_ASLEEP, CRASH_DECAY_PER_HOUR_ASLEEP)
    } else {
        (HUNGER_PER_HOUR_AWAKE, CRASH_DECAY_PER_HOUR_AWAKE)
    };
    s.t += minutes;
    s.energy = clamp100(s.energy + a.energy * minutes / a.duration);
    s.hunger = clamp100(s.hunger + hunger * hours);
    s.crash_risk = clamp100(s.crash_risk - decay * hours);
    match a.kind {
        Kind::Chore { id } => {
            if let Some(c) = s.day.chores.iter_mut().find(|c| c.id == id) {
                c.progress += minutes;
            }
        }
        Kind::Dev { project, task, worker } => {
            s.dev_minutes += minutes;
            projects::gain_xp(s, hours * XP_PER_HOUR);
            if let Some(p) = s.projects.iter_mut().find(|p| p.id == project) {
                projects::apply_work(p, task, hours, worker);
            }
        }
        _ => {}
    }
}

/// `auto`: the character decided to do this by themselves while the player was away.
pub fn finish(s: &mut State, auto: bool) {
    let everyday = if auto { Tone::Routine } else { Tone::Info };
    // Taken first, because finishing can start something new (a junk-food crash).
    let Some(a) = s.activity.take() else { return };
    match a.kind {
        Kind::Chore { id } => {
            if let Some(c) = s.day.chores.iter_mut().find(|c| c.id == id) {
                c.done = true;
            }
            s.day.auto_chores |= auto;
            log(s, everyday, id.def().done);
            if !s.day.chores_paid && s.day.chores.iter().all(|c| c.done) {
                s.day.chores_paid = true;
                let reward = s.day.chores_reward();
                s.money += reward;
                log(s, if auto { everyday } else { Tone::Good }, format!("Every chore done! Earned ${reward}."));
            }
        }
        Kind::Job { neighbor, pay } => {
            s.money += pay;
            s.goodwill = (s.goodwill + 1).min(GOODWILL_MAX);
            log(s, Tone::Good, format!("Finished the job for {}. Earned ${pay}.", neighbor.name()));
        }
        Kind::Eat { food } => {
            let f = food.def();
            s.hunger = clamp100(s.hunger - f.hunger);
            s.energy = clamp100(s.energy + f.energy);
            s.crash_risk = clamp100(s.crash_risk + f.risk);
            if let Some(d) = f.drop {
                s.effects.push(PendingDrop { at: s.t + d.after, energy: d.energy, name: d.name.into() });
            }
            log(s, everyday, format!("Finished: {}.", f.name.to_lowercase()));
            if s.crash_risk >= CRASH_LIMIT {
                crash(s);
            }
        }
        Kind::Rest => log(s, everyday, "Finished resting."),
        Kind::Sleep { crash } => {
            if crash {
                s.hunger = clamp100(s.hunger + CRASH_EXTRA_HUNGER);
                s.crash_risk = CRASH_RISK_AFTER;
            }
            start_next_day(s);
        }
        Kind::Dev { project, task, .. } => {
            let name = s.projects.iter().find(|p| p.id == project).map_or("", |p| &p.name).to_owned();
            log(s, Tone::Good, format!("Development session completed: {} on “{name}”.", task.name().to_lowercase()));
        }
    }
}

// ---------------------------------------------------------------- checks

/// Can the character drop what they're doing (if anything) and spend this much energy?
pub fn check_energy(s: &State, cost: i64) -> Outcome {
    if s.past_midnight() {
        return Err("It’s past midnight. Go to bed.".into());
    }
    let have = s.energy.floor() as i64;
    if have < cost {
        return Err(format!("Needs {cost} energy. You have {have}."));
    }
    Ok(())
}
pub fn check_free(s: &State) -> Outcome {
    match &s.activity {
        None => Ok(()),
        Some(a) if a.kind.interruptible() => Err("Finish or stop what you’re doing first.".into()),
        Some(_) => Err("Finish what you’re doing first.".into()),
    }
}
pub fn check_start(s: &State, cost: i64) -> Outcome {
    check_free(s)?;
    check_energy(s, cost)
}
pub fn check_eat(s: &State, food: FoodId) -> Outcome {
    check_free(s)?;
    let price = food.def().price;
    if s.money < price {
        return Err(format!("Costs ${price}. You have ${}.", s.money));
    }
    Ok(())
}

/// (minutes left, energy cost). A chore that was interrupted only costs what remains.
pub fn chore_remaining(s: &State, c: &ChoreEntry) -> (f64, i64) {
    let def = c.id.def();
    let left = (def.minutes - c.progress).max(0.0);
    (left, s.energy_cost(def.energy * left / def.minutes))
}
/// Energy an hour of rest would give right now.
pub fn rest_gain(s: &State) -> f64 {
    REST_ENERGY.min((REST_ENERGY_CAP - s.energy).max(0.0))
}
pub fn dev_cost(s: &State, minutes: u32) -> i64 {
    let setup: f64 = s.upgrades.iter().map(|u| u.def().energy).product();
    s.energy_cost(DEV_ENERGY_PER_HOUR * setup * f64::from(minutes) / 60.0)
}

pub struct SleepForecast {
    pub wake: f64,
    target: f64,
    /// Roughly how much energy the character wakes up with.
    pub energy: f64,
}
pub fn sleep_forecast(s: &State) -> SleepForecast {
    let wake = (f64::from(s.day.number) * DAY + WAKE_AT).max(s.t + MIN_SLEEP);
    let target = if hunger_level(s.hunger).1 > 1.0 { WAKE_ENERGY_HUNGRY } else { WAKE_ENERGY };
    let drops: f64 = s.effects.iter().filter(|e| e.at <= wake).map(|e| e.energy).sum();
    SleepForecast { wake, target, energy: (target.max(s.energy) - drops).max(0.0) }
}

// ---------------------------------------------------------------- actions

pub fn start_chore(s: &mut State, id: ChoreId) -> Outcome {
    let entry = s.day.chores.iter().find(|c| c.id == id && !c.done).ok_or("That chore isn’t on today’s list.")?;
    let (left, cost) = chore_remaining(s, entry);
    check_start(s, cost)?;
    let def = id.def();
    s.day.chores_started = true;
    begin(s, Kind::Chore { id }, def.doing.into(), def.pose, left.max(0.01), -cost as f64);
    Ok(())
}

pub fn eat(s: &mut State, food: FoodId) -> Outcome {
    check_eat(s, food)?;
    let def = food.def();
    s.money -= def.price;
    begin(s, Kind::Eat { food }, def.doing.into(), Pose::Eat, def.minutes, 0.0);
    Ok(())
}

pub fn rest(s: &mut State) -> Outcome {
    check_start(s, 0)?;
    let gain = rest_gain(s);
    begin(s, Kind::Rest, "Taking it easy".into(), Pose::Rest, REST_MINUTES, gain);
    Ok(())
}

pub fn go_to_bed(s: &mut State) -> Outcome {
    check_free(s)?;
    if !s.day.chores_paid {
        log(s, Tone::Bad, "Went to bed with chores left. No chore money today.");
    }
    let f = sleep_forecast(s);
    let gain = (f.target - s.energy).max(0.0);
    begin(s, Kind::Sleep { crash: false }, "Sleeping".into(), Pose::Sleep, f.wake - s.t, gain);
    Ok(())
}

/// What the character does by themselves while the player is away: free food, chores and sleep.
/// Never spends money, eats junk, takes jobs or starts development. May decide to do nothing.
pub fn fend_for_yourself(s: &mut State) {
    if s.t >= s.today_at(AUTO_BED_AT) {
        let _ = go_to_bed(s);
    } else if s.hunger >= AUTO_EAT_AT {
        let _ = eat(s, FoodId::Oatmeal);
    } else if let Some(id) = s.day.chores.iter().find(|c| !c.done).map(|c| c.id) {
        if start_chore(s, id).is_err() {
            let _ = rest(s);
        }
    }
}

fn crash(s: &mut State) {
    let lost = if s.day.chores_paid { "" } else { " No chore money today." };
    log(s, Tone::Bad, format!("Junk-food crash! Straight to bed.{lost}"));
    s.effects.clear();
    s.energy = 0.0;
    let length = sleep_forecast(s).wake - s.t;
    begin(s, Kind::Sleep { crash: true }, "Sleeping off a junk-food crash".into(), Pose::Sleep, length, CRASH_WAKE_ENERGY);
}

pub fn start_dev(s: &mut State, task: Task, minutes: u32) -> Outcome {
    if !DEV_SESSIONS.contains(&minutes) {
        return Err("Unknown session length.".into());
    }
    let (project, name) = projects::current(s).map(|p| (p.id, p.name.clone())).ok_or("Start a project first.")?;
    let cost = dev_cost(s, minutes);
    check_start(s, cost)?;
    let kind = Kind::Dev { project, task, worker: projects::player_as_worker(s) };
    begin(s, kind, format!("{} for “{name}”", task.doing()), Pose::Computer, f64::from(minutes), -cost as f64);
    Ok(())
}

/// Going to a neighbor's. Stops interruptible work first; progress on it is kept.
pub fn check_job(s: &State, job: JobId) -> Outcome {
    if s.activity.as_ref().is_some_and(|a| !a.kind.interruptible()) {
        return check_free(s);
    }
    check_energy(s, s.energy_cost(job.def().energy))
}
pub fn start_job(s: &mut State, job: JobId, neighbor: NeighborId) -> Outcome {
    check_job(s, job)?;
    if s.activity.is_some() {
        stop(s)?;
    }
    let (def, cost) = (job.def(), s.energy_cost(job.def().energy));
    let label = format!("{} for {}", def.doing, neighbor.name());
    begin(s, Kind::Job { neighbor, pay: def.pay }, label, def.pose, def.minutes, -cost as f64);
    Ok(())
}

pub fn stop(s: &mut State) -> Outcome {
    match s.activity.take() {
        Some(a) if a.kind.interruptible() => {
            log(s, Tone::Info, format!("Stopped early: {}.", lower_first(&a.label)));
            Ok(())
        }
        other => {
            s.activity = other;
            Err(Denied::from("There’s nothing to stop."))
        }
    }
}
