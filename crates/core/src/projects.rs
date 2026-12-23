//! Making and releasing games.

use crate::{balance::*, content::*, reviews, state::*, util::*, Outcome};

pub fn buy_software(s: &mut State, id: SoftwareId) -> Outcome {
    let def = id.def();
    if s.software.contains(&id) {
        return Err("You already own that.".into());
    }
    if s.money < def.price {
        return Err(format!("Costs ${}. You have ${}.", def.price, s.money));
    }
    s.money -= def.price;
    s.software.push(id);
    log(s, Tone::Good, format!("Bought {}. You can make games now!", def.name));
    Ok(())
}

pub fn current(s: &State) -> Option<&Project> {
    s.projects.iter().find(|p| Some(p.id) == s.current_project)
}
pub fn check_upgrade(s: &State, id: UpgradeId) -> Outcome {
    let def = id.def();
    if s.upgrades.contains(&id) {
        return Err("You already own that.".into());
    }
    if let Some(needed) = def.needs.filter(|n| !s.upgrades.contains(n)) {
        return Err(format!("Needs the {} first.", needed.def().name.to_lowercase()));
    }
    if s.money < def.price {
        return Err(format!("Costs ${}. You have ${}.", def.price, s.money));
    }
    Ok(())
}
/// A session already under way keeps the setup it started with.
pub fn buy_upgrade(s: &mut State, id: UpgradeId) -> Outcome {
    check_upgrade(s, id)?;
    s.money -= id.def().price;
    s.upgrades.push(id);
    log(s, Tone::Good, format!("Bought: {}. {}", id.def().name.to_lowercase(), id.def().effect));
    Ok(())
}

pub const MAX_LEVEL: u32 = LEVEL_XP.len() as u32 + 1;
pub fn level_at(xp: f64) -> u32 {
    // The tiny allowance stops rounding from hiding a level that has just been reached.
    1 + LEVEL_XP.iter().filter(|&&needed| xp + 1e-6 >= needed).count() as u32
}
pub fn gain_xp(s: &mut State, xp: f64) {
    let before = level_at(s.xp);
    s.xp += xp;
    for level in before + 1..=level_at(s.xp) {
        log(s, Tone::Good, format!("You’re now a level {level} developer! {}", level_perk(level)));
    }
}
fn ceiling_at(level: u32) -> f64 {
    (DEV_BASE_CEILING + DEV_CEILING_PER_LEVEL * f64::from(level - 1)).min(100.0)
}
fn bugs_at(level: u32) -> f64 {
    1.0 - FEWER_BUGS_PER_LEVEL * f64::from((level + 1).saturating_sub(CAREFUL_FROM_LEVEL))
}
/// What reaching a level gives, in words.
pub fn level_perk(level: u32) -> String {
    let speed = format!("{:.0}% more speed", DEV_SPEED_PER_LEVEL * 100.0);
    if level >= CAREFUL_FROM_LEVEL {
        format!("{speed}, and {:.0}% fewer new bugs.", FEWER_BUGS_PER_LEVEL * 100.0)
    } else {
        format!("{speed}, and every part of a game can reach {}.", ceiling_at(level))
    }
}
/// The player's level and setup, combined.
pub fn player_as_worker(s: &State) -> Worker {
    let level = level_at(s.xp);
    let mut w = Worker { ceiling: ceiling_at(level), speed: 1.0 + DEV_SPEED_PER_LEVEL * f64::from(level - 1), new_bugs: bugs_at(level), testing: 1.0 };
    for u in s.upgrades.iter().map(|u| u.def()) {
        w.speed *= u.speed;
        w.new_bugs *= u.new_bugs;
        w.testing *= u.testing;
    }
    w
}

pub fn create(s: &mut State, name: &str, genre: GenreId, premise: usize, focus: FocusId, scope: ScopeId) -> Outcome {
    let name: String = name.trim().chars().take(40).collect();
    if !s.software.contains(&SoftwareId::VisionWorkspace) {
        return Err("You need Vision Workspace first.".into());
    }
    if s.current_project.is_some() {
        return Err("Release your current game first.".into());
    }
    if name.is_empty() {
        return Err("Give your game a name.".into());
    }
    let mut quality = PerArea::default();
    *quality.get_mut(*Area::ALL.get(premise).ok_or("Pick a premise.")?) = PREMISE_BONUS;
    let id = new_id(s);
    log(s, Tone::Good, format!("Started a new project: “{name}”."));
    s.projects.push(Project { id, name, genre, premise, focus, scope, announcement: Announcement::Private, quality, bugs: 0.0, hours: 0.0, release: None });
    s.current_project = Some(id);
    Ok(())
}

/// Put some of a worker's hours into a project. Each area approaches the worker's ceiling and slows
/// down as it gets close: that's the diminishing return the player sees.
pub fn apply_work(p: &mut Project, task: Task, hours: f64, w: Worker) {
    p.hours += hours;
    let Some(area) = task.area() else {
        p.bugs *= (-TESTING_RATE * w.testing * w.speed * hours).exp();
        return;
    };
    let speed = w.speed * if p.focus.def().boosts == area { FOCUS_SPEED_BONUS } else { 1.0 };
    let q = p.quality.get_mut(area);
    *q += (w.ceiling - *q).max(0.0) * (1.0 - (-hours * speed / p.scope.def().hours).exp());
    let added = area.bugs_per_hour() * w.new_bugs;
    let fix = area.bug_fix_rate() * w.speed;
    if fix > 0.0 {
        // Fixing and adding at once settles where the two balance out (about 1 bug for polish).
        let balance = added / fix;
        p.bugs = balance + (p.bugs - balance) * (-fix * hours).exp();
    } else {
        p.bugs += added * hours;
    }
}

/// (quality gained, change in visible bugs) a session would bring.
pub fn forecast_work(s: &State, p: &Project, task: Task, minutes: u32) -> (f64, i64) {
    let mut after = p.clone();
    apply_work(&mut after, task, f64::from(minutes) / 60.0, player_as_worker(s));
    let gain = task.area().map_or(0.0, |a| after.quality.get(a) - p.quality.get(a));
    (gain, after.bugs.round() as i64 - p.bugs.round() as i64)
}
/// How close an area is to as good as this developer can make it.
pub fn area_status(s: &State, p: &Project, area: Area) -> &'static str {
    match p.quality.get(area) / player_as_worker(s).ceiling {
        x if x >= 0.95 => "About as good as you can make it",
        x if x >= 0.7 => "Getting hard to improve",
        x if x >= 0.4 => "Coming together",
        _ => "Plenty of room to improve",
    }
}

pub fn check_release(s: &State, p: &Project) -> Outcome {
    if matches!(&s.activity, Some(Activity { kind: Kind::Dev { project, .. }, .. }) if *project == p.id) {
        return Err("Finish or stop your development session first.".into());
    }
    if p.quality.story < MIN_TO_RELEASE || p.quality.gameplay < MIN_TO_RELEASE {
        return Err(format!("Not playable yet. Story and gameplay both need to reach {MIN_TO_RELEASE}."));
    }
    Ok(())
}

/// (score out of 100, points lost to bugs)
pub fn evaluate(p: &Project) -> (f64, f64) {
    let (genre, focus) = (p.genre.def(), p.focus.def());
    let (mut total, mut sum) = (0.0, 0.0);
    for &a in Area::ALL {
        let w = 1.0 + genre.weights.get(a) + focus.weights.get(a);
        total += w;
        sum += w * p.quality.get(a);
    }
    let bugs = p.bugs.round();
    let penalty = (bugs.min(MANY_BUGS) * BUG_PENALTY + (bugs - MANY_BUGS).max(0.0) * BUG_PENALTY_BEYOND) * genre.bug_forgiveness;
    (clamp100(sum / total - penalty), penalty)
}
/// About how many people would look at a new game: some always do, and popularity adds to them.
pub fn audience(s: &State) -> f64 {
    BASE_AUDIENCE + s.popularity as f64 * AUDIENCE_PER_POPULARITY
}
/// What reputation does to sales, where 1.0 is no change.
pub fn trust(s: &State) -> f64 {
    1.0 + s.reputation as f64 / REPUTATION_DIVISOR
}
/// XP for putting a game out. Finished, well-made games teach the most.
pub fn release_xp(scope: ScopeId, score: f64) -> i64 {
    (scope.def().release_xp * score / 100.0).round() as i64
}
fn expected_sales(s: &State, p: &Project) -> f64 {
    let quality = (evaluate(p).0 / 50.0).powi(2);
    audience(s) * quality * p.scope.def().reach * p.genre.def().reach * trust(s)
}
/// The honest (low, high) range of launch money.
pub fn forecast_release(s: &State, p: &Project) -> (i64, i64) {
    let (sales, price) = (expected_sales(s, p), p.scope.def().price);
    ((sales * (1.0 - LUCK)).floor() as i64 * price, (sales * (1.0 + LUCK)).ceil() as i64 * price)
}

pub fn release(s: &mut State, id: u32) -> Outcome {
    let p = s.projects.iter().find(|p| p.id == id && p.release.is_none()).cloned().ok_or("That game is already out.")?;
    check_release(s, &p)?;
    let (score, penalty) = evaluate(&p);
    let luck = 1.0 - LUCK + random(s) * 2.0 * LUCK;
    let sales = (expected_sales(s, &p) * luck).round();
    let money = sales as i64 * p.scope.def().price;
    let popularity = if score < 25.0 { -s.popularity.min(2) } else { ((sales.sqrt() * score / 100.0).round() as i64).max(1) };
    let reputation = (s.reputation + ((score - 45.0) / 4.0).round() as i64).clamp(-100, 100) - s.reputation;
    let xp = release_xp(p.scope, score);
    s.money += money;
    s.popularity += popularity;
    s.reputation += reputation;
    let result = Release {
        day: s.day.number,
        score: score.round() as i64,
        bug_penalty: penalty.round() as i64,
        sales: sales as i64,
        money,
        popularity,
        reputation,
        xp,
        reviews: reviews::write(s, &p, score),
    };
    if let Some(p) = s.projects.iter_mut().find(|p| p.id == id) {
        p.release = Some(result);
    }
    if s.current_project == Some(id) {
        s.current_project = None;
    }
    log(s, Tone::Good, format!("Released “{}”! {sales} sales, ${money}.", p.name));
    gain_xp(s, xp as f64);
    Ok(())
}
