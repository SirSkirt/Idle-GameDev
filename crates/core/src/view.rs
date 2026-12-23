//! Turns the state into JSON for the UI. Costs, forecasts and "why not" reasons are worked out
//! here, so the JS never needs to know a rule.

use crate::{activity, balance::*, content::*, engine, phone, projects, reviews, state::*, util::*, Outcome};
use serde_json::{json, Value};

/// null when allowed, otherwise the reason to show.
fn why_not(o: Outcome) -> Value {
    o.err().map_or(Value::Null, Value::String)
}

pub fn view(s: &State) -> Value {
    let (hunger_name, hunger_cost) = hunger_level(s.hunger);
    let bed = activity::sleep_forecast(s);
    json!({
        "day": s.day.number,
        "clock": clock(s.t),
        "hour": (s.t % DAY) / 60.0,
        "money": s.money,
        "energy": s.energy,
        "hunger": s.hunger,
        "hungerName": hunger_name,
        "hungerCost": hunger_cost,
        "crashRisk": s.crash_risk,
        "pastMidnight": s.past_midnight(),
        "popularity": s.popularity,
        "reputation": s.reputation,
        "speed": s.speed,
        "speeds": SPEEDS,
        "drops": s.effects.iter().map(|e| json!({ "name": e.name, "energy": e.energy, "in": duration(e.at - s.t) })).collect::<Vec<_>>(),
        "activity": s.activity.as_ref().map(|a| json!({
            "label": a.label,
            "pose": a.pose,
            "progress": (a.elapsed / a.duration).min(1.0),
            "left": duration(a.duration - a.elapsed),
            "realSecondsLeft": (a.duration - a.elapsed) / engine::rate(s),
            "endsAt": clock(s.t + a.duration - a.elapsed),
            "canStop": a.kind.interruptible(),
            "crash": matches!(a.kind, Kind::Sleep { crash: true }),
        })),
        "chores": {
            "reward": s.day.chores_reward(),
            "automatic": s.day.auto_chores,
            "fullReward": CHORES_REWARD,
            "started": s.day.chores_started,
            "paid": s.day.chores_paid,
            "list": s.day.chores.iter().map(|c| chore(s, c)).collect::<Vec<_>>(),
        },
        "foods": FoodId::ALL.iter().map(|&f| food(s, f)).collect::<Vec<_>>(),
        "rest": { "gain": activity::rest_gain(s).floor(), "cap": REST_ENERGY_CAP, "time": duration(REST_MINUTES), "whyNot": why_not(activity::check_start(s, 0)) },
        "bed": {
            "wakes": clock(bed.wake),
            "energy": bed.energy.round(),
            "hungry": hunger_cost > 1.0,
            "losesChores": !s.day.chores_paid,
            "misses": s.commitments.iter().filter(|c| c.deadline <= bed.wake).map(|c| c.neighbor.name()).collect::<Vec<_>>(),
            "whyNot": why_not(activity::check_free(s)),
        },
        "phone": {
            "goodwill": s.goodwill,
            "goodwillMax": GOODWILL_MAX,
            "calls": s.calls.iter().map(|c| call(s, c)).collect::<Vec<_>>(),
            "commitments": s.commitments.iter().map(|c| {
                let mut v = job(s, c.job, c.neighbor);
                v["id"] = json!(c.id);
                v["deadline"] = json!(when(s, c.deadline));
                v["today"] = json!(c.deadline <= s.today_at(DAY));
                v
            }).collect::<Vec<_>>(),
        },
        "computer": computer(s),
        "log": s.log.iter().rev().take(12).rev().collect::<Vec<_>>(),
    })
}

fn chore(s: &State, c: &ChoreEntry) -> Value {
    let (left, cost) = activity::chore_remaining(s, c);
    json!({
        "id": c.id, "name": c.id.def().name, "time": duration(left), "cost": cost, "done": c.done,
        "partial": c.progress > 0.0 && !c.done,
        "active": matches!(&s.activity, Some(Activity { kind: Kind::Chore { id }, .. }) if *id == c.id),
        "whyNot": why_not(activity::check_start(s, cost)),
    })
}
fn food(s: &State, id: FoodId) -> Value {
    let f = id.def();
    // Risk fades a little during the minutes it takes to eat, so work out where it really lands.
    let risk = clamp100((s.crash_risk - CRASH_DECAY_PER_HOUR_AWAKE * f.minutes / 60.0).max(0.0) + f.risk);
    json!({
        "id": id, "name": f.name, "blurb": f.blurb, "price": f.price, "time": duration(f.minutes),
        "hunger": f.hunger, "energy": f.energy,
        "drop": f.drop.map(|d| json!({ "energy": d.energy, "after": duration(d.after) })),
        "risk": f.risk, "riskAfter": risk, "crashes": f.risk > 0.0 && risk >= CRASH_LIMIT,
        "whyNot": why_not(activity::check_eat(s, id)),
    })
}
fn job(s: &State, id: JobId, neighbor: NeighborId) -> Value {
    let j = id.def();
    json!({
        "name": j.name, "ask": j.ask, "neighbor": neighbor.name(), "pay": j.pay, "time": duration(j.minutes),
        "cost": s.energy_cost(j.energy), "whyNot": why_not(activity::check_job(s, id)),
        "interrupts": s.activity.as_ref().filter(|a| a.kind.interruptible()).map(|a| lower_first(&a.label)),
    })
}
fn call(s: &State, c: &Call) -> Value {
    let mut v = job(s, c.job, c.neighbor);
    v["id"] = json!(c.id);
    v["status"] = json!(c.status);
    v["expires"] = json!(when(s, c.expires_at));
    v["later"] = phone::later_option(s).map_or(Value::Null, |o| json!({ "whyNot": why_not(o), "deadline": when(s, phone::later_deadline(s)) }));
    v
}

fn computer(s: &State) -> Value {
    let option = |id: Value, name: &str, effect: &str| json!({ "id": id, "name": name, "effect": effect });
    json!({
        "developer": developer(s),
        "upgrades": UpgradeId::ALL.iter().map(|&id| {
            let d = id.def();
            json!({ "id": id, "name": d.name, "blurb": d.blurb, "effect": d.effect, "price": d.price,
                "owned": s.upgrades.contains(&id), "whyNot": why_not(projects::check_upgrade(s, id)) })
        }).collect::<Vec<_>>(),
        "career": career(s),
        "software": SoftwareId::ALL.iter().map(|&id| {
            let d = id.def();
            json!({ "id": id, "name": d.name, "blurb": d.blurb, "price": d.price, "owned": s.software.contains(&id) })
        }).collect::<Vec<_>>(),
        "options": {
            "genres": GenreId::ALL.iter().map(|&id| {
                let d = id.def();
                let mut v = option(json!(id), d.name, d.effect);
                v["premises"] = d.premises.iter().zip(Area::ALL).map(|(text, area)| {
                    json!({ "name": text, "effect": format!("Head start: +{PREMISE_BONUS} {}", area.name().to_lowercase()) })
                }).collect();
                v
            }).collect::<Vec<_>>(),
            "focuses": FocusId::ALL.iter().map(|&id| option(json!(id), id.def().name, id.def().effect)).collect::<Vec<_>>(),
            "scopes": ScopeId::ALL.iter().map(|&id| option(json!(id), id.def().name, id.def().effect)).collect::<Vec<_>>(),
        },
        "project": projects::current(s).map(|p| project(s, p)),
        "released": s.projects.iter().rev().filter_map(|p| {
            let r = p.release.as_ref()?;
            let (best, worst) = reviews::extremes(p);
            let mut v = json!({ "id": p.id, "name": p.name, "summary": summary(p), "strongest": best.name(), "weakest": worst.name(), "hours": p.hours.round(), "bugs": p.bugs.round(), "premise": p.genre.def().premises[p.premise], "genre": p.genre.def().name, "scope": p.scope.def().name, "focus": p.focus.def().name, "price": p.scope.def().price });
            v["result"] = json!(r);
            v["daysLeft"] = json!(r.coming_sales.len());
            Some(v)
        }).collect::<Vec<_>>(),
    })
}
fn developer(s: &State) -> Value {
    let (level, w) = (projects::level_at(s.xp), projects::player_as_worker(s));
    let start = if level > 1 { LEVEL_XP[level as usize - 2] } else { 0.0 };
    let next = LEVEL_XP.get(level as usize - 1);
    json!({
        "level": level,
        "levelMax": projects::MAX_LEVEL,
        "progress": next.map_or(1.0, |n| (s.xp - start) / (n - start)),
        "xp": s.xp.floor(),
        "nextXp": next,
        "nextPerk": next.map(|_| projects::level_perk(level + 1)),
        "xpPerHour": XP_PER_HOUR,
        "speed": (w.speed * 100.0).round(),
        "ceiling": w.ceiling,
        "newBugs": (w.new_bugs * 100.0).round(),
        "testing": (w.speed * w.testing * 100.0).round(),
        "sessionCost": activity::dev_cost(s, 60),
    })
}
fn career(s: &State) -> Value {
    let out: Vec<_> = s.projects.iter().filter_map(|p| p.release.as_ref()).collect();
    json!({
        "games": out.len(),
        "sales": out.iter().map(|r| r.sales).sum::<i64>(),
        "money": out.iter().map(|r| r.money).sum::<i64>(),
        "best": out.iter().map(|r| r.score).max(),
        "audience": projects::audience(s).round(),
        "trust": ((projects::trust(s) - 1.0) * 100.0).round(),
        "fromRecord": (projects::trust_parts(s).0 * 100.0).round(),
        "fromReputation": (projects::trust_parts(s).1 * 100.0).round(),
        "recentAverage": projects::recent_average(s).map(f64::round),
    })
}
fn summary(p: &Project) -> String {
    format!("{} {} · {}", p.scope.def().name, p.genre.def().name.to_lowercase(), p.focus.def().name.to_lowercase())
}
fn project(s: &State, p: &Project) -> Value {
    let (score, penalty) = projects::evaluate(p);
    let launch = projects::forecast_release(s, p);
    json!({
        "id": p.id, "name": p.name, "summary": summary(p), "premise": p.genre.def().premises[p.premise],
        "bugs": p.bugs.round(), "hours": p.hours,
        "tasks": Task::ALL.iter().map(|&t| json!({
            "id": t, "name": t.name(),
            "quality": t.area().map(|a| p.quality.get(a)),
            "status": t.area().map(|a| projects::area_status(s, p, a)),
            "fixesBugs": t.area().is_some_and(|a| a.bug_fix_rate() > 0.0),
            "boosted": t.area() == Some(p.focus.def().boosts),
            "sessions": DEV_SESSIONS.iter().map(|&m| {
                let (gain, bugs) = projects::forecast_work(s, p, t, m);
                json!({ "gain": gain, "bugs": bugs })
            }).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "sessions": DEV_SESSIONS.iter().map(|&m| {
            let cost = activity::dev_cost(s, m);
            json!({ "minutes": m, "time": duration(f64::from(m)), "cost": cost, "whyNot": why_not(activity::check_start(s, cost)) })
        }).collect::<Vec<_>>(),
        "release": { "whyNot": why_not(projects::check_release(s, p)), "score": score.round(), "bugPenalty": penalty.round(), "opening": launch.opening, "days": SALES_DAYS, "low": launch.low, "high": launch.high },
    })
}
