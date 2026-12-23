use idle_gamedev_core::{activity, balance::*, content::*, dispatch, engine::*, phone, projects, session::{parse, Session}, state::*, view::view, Action as A};

fn game() -> State {
    State::new(0.0, 7)
}
/// Let the current activity (and anything it leads to) run out.
fn finish(s: &mut State) {
    while s.activity.is_some() {
        advance(s, realistic(s));
    }
}
fn realistic(s: &State) -> f64 {
    let a = s.activity.as_ref().unwrap();
    (a.duration - a.elapsed) / rate(s)
}
/// Money a release has made and will still make.
fn week(p: &Project) -> i64 {
    let r = p.release.as_ref().unwrap();
    r.money + r.coming_sales.iter().sum::<i64>() * p.scope.def().price
}
fn act(s: &mut State, a: A) {
    dispatch(s, a.clone()).unwrap_or_else(|e| panic!("{a:?}: {e}"));
}
fn has_log(s: &State, text: &str) -> bool {
    s.log.iter().any(|l| l.text.contains(text))
}
fn with_project(scope: ScopeId) -> State {
    let mut s = game();
    s.day.call_at = None;
    s.money = 100;
    act(&mut s, A::BuySoftware { software: SoftwareId::VisionWorkspace });
    act(&mut s, A::CreateProject { name: "Test".into(), genre: GenreId::Mystery, premise: 0, focus: FocusId::Story, scope });
    s
}
/// Work on the current project without spending the character's energy.
fn work(s: &mut State, task: Task, hours: f64) {
    let w = projects::player_as_worker(s);
    projects::apply_work(s.projects.last_mut().unwrap(), task, hours, w);
}

#[test]
fn time_passes_while_idle_but_not_in_menus() {
    let mut s = game();
    assert_eq!(sync_to(&mut s, 5_000.0, true), None);
    assert_eq!((s.t, s.hunger), (START_TIME, START_HUNGER));
    sync_to(&mut s, 10_000.0, false);
    assert!((s.t - START_TIME - 5.0).abs() < 1e-6 && s.hunger > START_HUNGER);
    // Busy characters carry on while the player reads.
    act(&mut s, A::Rest);
    sync_to(&mut s, 15_000.0, true);
    assert!((s.t - START_TIME - 10.0).abs() < 1e-6);
}

#[test]
fn nodding_off_at_two() {
    let mut s = game();
    advance(&mut s, 19.0 * 60.0 - 1.0);
    assert!(s.activity.is_none());
    advance(&mut s, 2.0);
    assert!(matches!(s.activity.as_ref().unwrap().kind, Kind::Sleep { crash: false }));
    finish(&mut s);
    assert_eq!((s.day.number, s.t), (2, 1440.0 + 8.0 * 60.0));
}

/// Leave for this many real seconds.
fn leave(s: &mut State, seconds: f64) -> f64 {
    let now = s.last_real + seconds * 1000.0;
    sync_to(s, now, false).expect("should count as away")
}

#[test]
fn away_time_is_slow_and_limited() {
    let mut s = game();
    assert!((leave(&mut s, 3600.0) - 240.0).abs() < 1e-3);
    let mut s = game();
    assert!((leave(&mut s, 1e7) - AWAY_MAX_MINUTES).abs() < 1e-3);
    assert_eq!(s.day.number, 3);
    // A started activity finishes at normal speed first.
    let mut s = game();
    s.day.call_at = None;
    act(&mut s, A::StartChore { chore: ChoreId::Laundry });
    leave(&mut s, 30.0);
    assert!(s.day.chores[3].done && !s.day.auto_chores);
}

#[test]
fn automatic_chores_pay_half() {
    let mut s = game();
    s.day.call_at = None;
    leave(&mut s, 3600.0);
    assert_eq!((s.money, s.day.chores_paid, s.day.auto_chores), (START_MONEY + CHORES_REWARD_AUTO, true, true));
    assert!(has_log(&s, "Did 4 chores without you and earned $10"));
    // One automatic chore is enough to halve the day.
    let mut s = game();
    s.day.call_at = None;
    for chore in [ChoreId::Dishes, ChoreId::Sweep, ChoreId::Garbage] {
        act(&mut s, A::StartChore { chore });
        finish(&mut s);
    }
    leave(&mut s, 1200.0);
    assert_eq!(s.money, START_MONEY + CHORES_REWARD_AUTO);
}

#[test]
fn the_character_copes_while_away() {
    for seed in 0..30 {
        let mut s = State::new(0.0, seed);
        (s.money, s.energy, s.hunger) = (0, 5.0, 95.0);
        for _ in 0..5 {
            leave(&mut s, 50_000.0);
            assert!(s.hunger < 90.0 && s.crash_risk == 0.0 && s.projects.is_empty());
        }
        // Two days at a time, at half pay.
        assert!(s.money > 0 && s.money <= 11 * CHORES_REWARD_AUTO, "{}", s.money);
    }
}

#[test]
fn promises_wait_while_away() {
    let (mut s, call) = ringing();
    act(&mut s, A::PromiseLater { call });
    leave(&mut s, 1e6);
    assert_eq!((s.goodwill, s.commitments.len()), (3, 1));
    assert!(s.commitments[0].deadline > s.t + 60.0 && has_log(&s, "still waiting"));
}

#[test]
fn chores_pay_once_when_all_done() {
    let mut s = game();
    s.day.call_at = None;
    for (i, id) in FIRST_DAY_CHORES.into_iter().enumerate() {
        assert_eq!(s.money, START_MONEY, "paid after only {i} chores");
        act(&mut s, A::StartChore { chore: id });
        finish(&mut s);
    }
    assert_eq!(s.money, START_MONEY + CHORES_REWARD);
    assert!(dispatch(&mut s, A::StartChore { chore: ChoreId::Dishes }).is_err());
}

#[test]
fn bed_forfeits_unfinished_chores_and_starts_a_new_day() {
    let mut s = game();
    s.day.call_at = None;
    act(&mut s, A::StartChore { chore: ChoreId::Dishes });
    finish(&mut s);
    act(&mut s, A::GoToBed);
    finish(&mut s);
    assert_eq!((s.day.number, s.money, s.t), (2, START_MONEY, 1440.0 + WAKE_AT));
    assert_eq!(s.energy, 100.0);
    assert!(s.day.chores.iter().all(|c| !c.done) && !s.day.chores_started);
}

#[test]
fn only_one_activity_and_stopping_keeps_progress() {
    let mut s = game();
    s.day.call_at = None;
    act(&mut s, A::StartChore { chore: ChoreId::Dishes });
    assert!(dispatch(&mut s, A::Rest).is_err());
    advance(&mut s, 10.0);
    act(&mut s, A::Stop);
    assert_eq!(s.day.chores[0].progress, 10.0);
    act(&mut s, A::StartChore { chore: ChoreId::Dishes });
    assert_eq!(s.activity.as_ref().unwrap().duration, 10.0);
    finish(&mut s);
    assert!((s.energy - (START_ENERGY - 6.0)).abs() < 1e-6, "interrupting must not change the total cost");
}

#[test]
fn small_ticks_match_big_ones() {
    for kind in 0..3 {
        let mut live = with_project(ScopeId::Small);
        live.day.call_at = Some(live.t + 20.0);
        live.effects.push(PendingDrop { at: live.t + 33.3, energy: 20.0, name: "Sugar drop".into() });
        live.commitments.push(Commitment { id: 999, job: JobId::Mow, neighbor: NeighborId::Pham, deadline: live.t + 50.0 });
        live.energy = 45.0;
        let action = match kind {
            0 => A::StartDev { task: Task::Gameplay, minutes: 120 },
            1 => A::GoToBed,
            _ => A::Rest,
        };
        act(&mut live, action);
        let mut offline = live.clone();
        for _ in 0..4_000 {
            advance(&mut live, 0.25);
        }
        advance(&mut offline, 1000.0);
        let logs = |s: &State| s.log.iter().map(|l| l.text.clone()).collect::<Vec<_>>();
        assert_eq!(logs(&live), logs(&offline));
        for (a, b) in [(live.t, offline.t), (live.energy, offline.energy), (live.hunger, offline.hunger), (live.crash_risk, offline.crash_risk), (live.projects[0].quality.gameplay, offline.projects[0].quality.gameplay), (live.projects[0].bugs, offline.projects[0].bugs)] {
            assert!((a - b).abs() < 1e-3, "kind {kind}: {a} vs {b}");
        }
    }
}

#[test]
fn junk_food_boosts_then_drops() {
    let mut s = game();
    s.day.call_at = None;
    s.energy = 50.0;
    act(&mut s, A::Eat { food: FoodId::Candy });
    finish(&mut s);
    assert_eq!((s.energy, s.crash_risk), (65.0, 25.0));
    act(&mut s, A::Rest);
    finish(&mut s);
    act(&mut s, A::Rest);
    finish(&mut s);
    assert!(s.effects.is_empty() && has_log(&s, "Sugar drop"));
}

#[test]
fn too_much_junk_forces_bed_and_costs_chore_money() {
    let mut s = game();
    s.money = 50;
    for _ in 0..3 {
        if s.activity.is_none() {
            act(&mut s, A::Eat { food: FoodId::EnergyDrink });
            advance(&mut s, 5.0);
        }
    }
    let hunger = s.hunger;
    assert!(matches!(s.activity.as_ref().unwrap().kind, Kind::Sleep { crash: true }));
    assert!(dispatch(&mut s, A::Stop).is_err());
    finish(&mut s);
    assert_eq!((s.day.number, s.energy, s.money), (2, CRASH_WAKE_ENERGY, 50 - 12));
    assert!(s.hunger > hunger + CRASH_EXTRA_HUNGER && s.effects.is_empty());
}

#[test]
fn the_food_menu_warns_about_a_crash_exactly_when_one_would_happen() {
    for risk in [0.0, 50.0, 59.9, 60.0, 60.24, 60.26, 75.0, 75.2, 75.3, 99.0] {
        for (i, &food) in FoodId::ALL.iter().enumerate() {
            let mut s = game();
            s.money = 50;
            s.crash_risk = risk;
            let warned = view(&s)["foods"][i]["crashes"].as_bool().unwrap();
            act(&mut s, A::Eat { food });
            advance(&mut s, 60.0);
            assert_eq!(warned, has_log(&s, "crash!"), "{food:?} at risk {risk}");
        }
    }
}

#[test]
fn never_stuck_at_rock_bottom() {
    let mut s = game();
    (s.money, s.energy, s.hunger, s.day.call_at) = (0, 0.0, 100.0, None);
    act(&mut s, A::Eat { food: FoodId::Oatmeal });
    finish(&mut s);
    act(&mut s, A::Rest);
    finish(&mut s);
    act(&mut s, A::GoToBed);
    finish(&mut s);
    assert!(s.energy >= WAKE_ENERGY_HUNGRY - 1.0);
    // Even staying up past midnight leaves food and bed available.
    s.t = f64::from(s.day.number) * 1440.0 + 60.0;
    assert!(dispatch(&mut s, A::Rest).is_err());
    act(&mut s, A::Eat { food: FoodId::Oatmeal });
    finish(&mut s);
    act(&mut s, A::GoToBed);
    finish(&mut s);
    assert_eq!(s.day.number, 3);
}

/// Day 1 always rings during the chores.
fn ringing() -> (State, u32) {
    let mut s = game();
    for chore in [ChoreId::Dishes, ChoreId::Sweep] {
        act(&mut s, A::StartChore { chore });
        advance(&mut s, 20.0);
    }
    let id = phone::ringing(&s).expect("phone should be ringing").id;
    (s, id)
}

#[test]
fn accepting_a_call_interrupts_and_pays_after_the_job() {
    let (mut s, call) = ringing();
    act(&mut s, A::AnswerPhone { call });
    let pay = s.calls[0].job.def().pay;
    act(&mut s, A::AcceptJob { call });
    assert!(matches!(s.activity.as_ref().unwrap().kind, Kind::Job { .. }));
    assert_eq!((s.day.chores[1].progress, s.calls.len(), s.money), (20.0, 0, START_MONEY));
    assert!(dispatch(&mut s, A::Stop).is_err());
    finish(&mut s);
    assert_eq!(s.money, START_MONEY + pay);
}

#[test]
fn unanswered_calls_become_voicemail_then_expire() {
    let (mut s, call) = ringing();
    act(&mut s, A::Stop);
    act(&mut s, A::Rest);
    finish(&mut s);
    assert_eq!(s.calls[0].status, CallStatus::Voicemail);
    act(&mut s, A::GoToBed);
    finish(&mut s);
    assert!(s.calls.is_empty());
    assert!(dispatch(&mut s, A::AcceptJob { call }).is_err());
}

#[test]
fn leaving_the_app_sends_the_call_to_voicemail() {
    let mut s = game();
    act(&mut s, A::StartChore { chore: ChoreId::Dishes });
    finish(&mut s);
    act(&mut s, A::StartChore { chore: ChoreId::Sweep });
    // The chore ends while the phone is still ringing.
    assert!(sync_to(&mut s, 60_000.0, false).is_some());
    assert_eq!(s.calls[0].status, CallStatus::Voicemail);
    assert!(has_log(&s, "left you a voicemail"));
}

#[test]
fn later_needs_the_chores_list_started() {
    let mut s = game();
    phone::place_call(&mut s);
    let call = s.calls[0].id;
    assert!(view(&s)["phone"]["calls"][0]["later"].is_null());
    assert!(dispatch(&mut s, A::PromiseLater { call }).is_err());
    act(&mut s, A::StartChore { chore: ChoreId::Dishes });
    act(&mut s, A::PromiseLater { call });
    assert_eq!(s.commitments[0].deadline, 1440.0 + LATER_DEADLINE_AT);
}

#[test]
fn promises_can_be_kept_or_broken() {
    let (mut s, call) = ringing();
    act(&mut s, A::PromiseLater { call });
    let mut kept = s.clone();
    act(&mut kept, A::StartPromisedJob { commitment: call });
    finish(&mut kept);
    assert_eq!((kept.goodwill, kept.commitments.len()), (3, 0));

    act(&mut s, A::Stop);
    for _ in 0..2 {
        act(&mut s, A::GoToBed);
        finish(&mut s);
    }
    assert_eq!((s.goodwill, s.commitments.len()), (2, 0));
    assert!(has_log(&s, "Broke your promise"));
    s.goodwill = 1;
    s.day.chores_started = true;
    assert!(phone::later_option(&s).unwrap().is_err());
}

#[test]
fn development_needs_software_and_has_diminishing_returns() {
    let mut s = game();
    s.money = 74;
    assert!(dispatch(&mut s, A::BuySoftware { software: SoftwareId::VisionWorkspace }).is_err());
    assert!(dispatch(&mut s, A::StartDev { task: Task::Story, minutes: 60 }).is_err());

    let mut s = with_project(ScopeId::Tiny);
    let (first, _) = projects::forecast_work(&s, projects::current(&s).unwrap(), Task::Story, 60);
    work(&mut s, Task::Story, 6.0);
    let (later, _) = projects::forecast_work(&s, projects::current(&s).unwrap(), Task::Story, 60);
    assert!(later < first / 4.0);
    work(&mut s, Task::Story, 500.0);
    assert!(s.projects[0].quality.story <= 80.0);
    let bugs = s.projects[0].bugs;
    work(&mut s, Task::Testing, 4.0);
    assert!(s.projects[0].bugs < bugs / 5.0);
}

#[test]
fn polishing_fixes_more_bugs_than_it_adds() {
    for xp in [0.0, 1000.0] {
        let mut s = with_project(ScopeId::Ambitious);
        s.xp = xp;
        s.projects[0].bugs = 44.0;
        s.projects[0].quality.polish = 97.0; // still worth it when polish itself is maxed out
        let p = projects::current(&s).unwrap();
        let polish = projects::forecast_work(&s, p, Task::Polish, 60).1;
        let testing = projects::forecast_work(&s, p, Task::Testing, 60).1;
        assert!(polish <= -5 && testing < polish, "polish {polish}, testing {testing}");
        for _ in 0..60 {
            let before = s.projects[0].bugs;
            work(&mut s, Task::Polish, 1.0);
            assert!(s.projects[0].bugs < before);
        }
        // A spotless game can pick up a stray bug, but never a pile of them.
        s.projects[0].bugs = 0.0;
        work(&mut s, Task::Polish, 500.0);
        assert!(s.projects[0].bugs <= 1.5);
    }
}

#[test]
fn a_dev_session_does_what_the_forecast_said() {
    let mut s = with_project(ScopeId::Tiny);
    let (gain, bugs) = projects::forecast_work(&s, projects::current(&s).unwrap(), Task::Gameplay, 120);
    act(&mut s, A::StartDev { task: Task::Gameplay, minutes: 120 });
    finish(&mut s);
    assert!((s.projects[0].quality.gameplay - gain).abs() < 1e-6);
    assert_eq!(s.projects[0].bugs.round() as i64, bugs);
}

#[test]
fn a_polished_tiny_game_beats_a_rushed_ambitious_one() {
    let mut tiny = with_project(ScopeId::Tiny);
    let mut big = with_project(ScopeId::Ambitious);
    for s in [&mut tiny, &mut big] {
        for t in [Task::Story, Task::Gameplay, Task::Polish, Task::Testing] {
            work(s, t, 4.0);
        }
        let money = s.money;
        let project = s.current_project.unwrap();
        let launch = projects::forecast_release(s, &s.projects[0]);
        act(s, A::ReleaseGame { project });
        let r = s.projects[0].release.as_ref().unwrap();
        let total = week(&s.projects[0]);
        assert!(total >= launch.low && total <= launch.high, "{total} not in {}..{}", launch.low, launch.high);
        assert_eq!((s.money, r.reviews.len(), s.current_project), (money + r.money, 3, None));
    }
    let r = |s: &State| s.projects[0].release.clone().unwrap();
    assert!(r(&tiny).score > r(&big).score && r(&tiny).reputation > 0 && r(&big).reputation < 0);
}

#[test]
fn every_design_can_succeed() {
    let mut scores = vec![];
    for &genre in GenreId::ALL {
        for &focus in FocusId::ALL {
            for premise in 0..3 {
                let mut s = with_project(ScopeId::Small);
                (s.projects[0].genre, s.projects[0].focus, s.projects[0].premise) = (genre, focus, premise);
                for t in [Task::Story, Task::Gameplay, Task::Polish, Task::Testing] {
                    work(&mut s, t, 7.0);
                }
                scores.push(projects::evaluate(&s.projects[0]).0);
            }
        }
    }
    let (min, max) = scores.iter().fold((100f64, 0f64), |(a, b), &x| (a.min(x), b.max(x)));
    assert!(min > 45.0 && max - min < 12.0, "{min}..{max}");
}

#[test]
fn saves_survive_a_round_trip_and_reject_junk() {
    let (s, _) = ringing();
    assert_eq!(parse(&serde_json::to_string(&s).unwrap()).unwrap(), s);
    for bad in ["", "nope", "[]", "{}", r#"{"version":1}"#, r#"{"version":99}"#] {
        assert!(parse(bad).is_err());
    }
}

#[test]
fn a_session_resumes_from_disk_and_keeps_unreadable_saves() {
    let dir = std::env::temp_dir().join(format!("idle-gamedev-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let path = dir.join("save.json");
    let mut a = Session::open(&path, 0.0);
    a.act(A::StartChore { chore: ChoreId::Dishes }, 0.0);
    drop(a);
    let v = Session::open(&path, 1.0).tick(20_500.0, false);
    assert!(v["away"]["lines"][0]["text"].as_str().unwrap().contains("dishes"));
    assert_eq!(v["clock"], "7:20 AM");

    std::fs::write(&path, "{broken").unwrap();
    let v = Session::open(&path, 5.0).tick(5.0, false);
    assert!(v["saveError"].is_string() && v["day"] == 1);
    assert!(std::fs::read_dir(&dir).unwrap().any(|f| f.unwrap().file_name().to_string_lossy().contains("unreadable")));
    std::fs::remove_dir_all(&dir).unwrap();
}

/// A sensible but unremarkable player, start to first release. Guards the game's pacing.
#[test]
fn a_normal_playthrough_reaches_a_good_first_release() {
    let (mut days_to_buy, mut days_to_release, mut money) = (vec![], vec![], vec![]);
    for seed in 0..40 {
        let mut s = State::new(0.0, seed * 7919);
        let mut bought = 0;
        let r = loop {
            assert!(s.day.number < 30, "seed {seed} is going nowhere");
            if s.hunger >= 55.0 && s.activity.is_none() {
                let food = if s.money >= 12 { FoodId::Sandwich } else { FoodId::Oatmeal };
                act(&mut s, A::Eat { food });
                finish(&mut s);
            }
            if let Some(call) = s.calls.first().map(|c| c.id) {
                if dispatch(&mut s, A::AcceptJob { call }).is_ok() {
                    finish(&mut s);
                }
            }
            if bought == 0 && dispatch(&mut s, A::BuySoftware { software: SoftwareId::VisionWorkspace }).is_ok() {
                bought = s.day.number;
                act(&mut s, A::CreateProject { name: "First".into(), genre: GenreId::Comedy, premise: 1, focus: FocusId::Choices, scope: ScopeId::Tiny });
            }
            let next = s.day.chores.iter().find(|c| !c.done).map(|c| c.id);
            if next.is_some_and(|chore| dispatch(&mut s, A::StartChore { chore }).is_ok()) {
                finish(&mut s);
                continue;
            }
            if let Some(p) = projects::current(&s).cloned() {
                let weakest = Area::ALL.iter().copied().min_by(|a, b| p.quality.get(*a).total_cmp(&p.quality.get(*b))).unwrap();
                let done = p.quality.get(weakest) > 55.0;
                if done && p.bugs < 1.5 {
                    act(&mut s, A::ReleaseGame { project: p.id });
                    break s.projects[0].release.clone().unwrap();
                }
                let task = Task::ALL.iter().copied().find(|t| t.area() == if done { None } else { Some(weakest) }).unwrap();
                if dispatch(&mut s, A::StartDev { task, minutes: 60 }).is_ok() {
                    finish(&mut s);
                    continue;
                }
            }
            act(&mut s, A::GoToBed);
            finish(&mut s);
        };
        assert!(r.score >= 50 && r.money > 0 && r.reputation > 0);
        let total = week(&s.projects[0]);
        days_to_buy.push(bought);
        days_to_release.push(r.day);
        money.push(total);
    }
    for v in [&mut days_to_buy, &mut days_to_release] {
        v.sort();
    }
    money.sort();
    println!("bought on day {}..{} (median {}), released on day {}..{} (median {}), launch week money {}..{}", days_to_buy[0], days_to_buy[39], days_to_buy[20], days_to_release[0], days_to_release[39], days_to_release[20], money[0], money[39]);
    assert!((3..=5).contains(&days_to_buy[20]) && days_to_release[39] <= 14);
}

#[test]
fn a_version_1_save_keeps_everything() {
    let old: serde_json::Value = serde_json::from_str(include_str!("saves/v1.json")).unwrap();
    let mut s = parse(include_str!("saves/v1.json")).unwrap();
    assert_eq!((s.version, s.money, s.popularity, s.reputation), (SAVE_VERSION, old["money"].as_i64().unwrap(), 10, 11));
    assert_eq!(s.projects.len(), 2);
    assert_eq!(s.projects[0].name, "Mystery Castle");
    let r = s.projects[0].release.clone().unwrap();
    assert_eq!((r.score, r.sales, r.reviews.len()), (91, old["projects"][0]["release"]["sales"].as_i64().unwrap(), 3));
    // Level 6 with 95 hours stays level 6, with its ceiling of 100, plus XP for the release.
    assert_eq!((projects::level_at(s.xp), projects::player_as_worker(&s).ceiling, r.xp), (6, 100.0, 319));
    // The session that was running still finishes.
    finish(&mut s);
    assert!(s.projects[1].quality.gameplay > 20.0);
}

#[test]
fn no_old_level_is_lost() {
    for hours in 0..120 {
        let mut old: serde_json::Value = serde_json::from_str(include_str!("saves/v1.json")).unwrap();
        old["dev_minutes"] = (hours * 60).into();
        old["projects"] = serde_json::json!([]);
        old["activity"] = serde_json::Value::Null;
        let s = parse(&old.to_string()).unwrap();
        assert!(projects::level_at(s.xp) >= (1 + hours / 10).min(6), "{hours}h");
    }
}

#[test]
fn opening_an_old_save_backs_it_up_first() {
    let dir = std::env::temp_dir().join(format!("idle-gamedev-upgrade-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("save.json");
    std::fs::write(&path, include_str!("saves/v1.json")).unwrap();
    let v = Session::open(&path, 0.0).tick(1e9, false);
    assert!(v["saveError"].is_null() && v["computer"]["career"]["games"] == 1);
    assert_eq!(std::fs::read_to_string(dir.join("save.v1-backup.json")).unwrap(), include_str!("saves/v1.json"));
    assert!(std::fs::read_to_string(&path).unwrap().contains("\"version\":3"));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn work_and_releases_both_give_xp() {
    let mut s = with_project(ScopeId::Tiny);
    act(&mut s, A::StartDev { task: Task::Story, minutes: 120 });
    finish(&mut s);
    assert!((s.xp - 20.0).abs() < 1e-6);
    s.xp = 99.0;
    act(&mut s, A::StartDev { task: Task::Gameplay, minutes: 240 });
    finish(&mut s);
    assert!(has_log(&s, "level 2 developer"));
    let (before, project) = (s.xp, s.current_project.unwrap());
    act(&mut s, A::ReleaseGame { project });
    let r = s.projects[0].release.as_ref().unwrap();
    assert!(r.xp > 0 && s.xp == before + r.xp as f64);
}

#[test]
fn every_level_is_worth_having() {
    let mut s = game();
    let mut last = projects::player_as_worker(&s);
    for xp in LEVEL_XP {
        s.xp = xp;
        let w = projects::player_as_worker(&s);
        assert!(w.speed > last.speed && (w.ceiling > last.ceiling || w.new_bugs < last.new_bugs));
        last = w;
    }
    assert_eq!((projects::level_at(s.xp), last.ceiling), (projects::MAX_LEVEL, 100.0));
}

#[test]
fn upgrades_do_what_they_say() {
    let mut s = with_project(ScopeId::Small);
    s.projects[0].bugs = 40.0;
    s.money = 249;
    assert!(dispatch(&mut s, A::BuyUpgrade { upgrade: UpgradeId::Desk }).is_err());
    s.money = 10_000;
    assert!(dispatch(&mut s, A::BuyUpgrade { upgrade: UpgradeId::Workstation }).unwrap_err().contains("better computer"));
    let look = |s: &State, t| projects::forecast_work(s, projects::current(s).unwrap(), t, 240);
    let (cost, story, build, test) = (activity::dev_cost(&s, 60), look(&s, Task::Story), look(&s, Task::Gameplay), look(&s, Task::Testing));
    act(&mut s, A::BuyUpgrade { upgrade: UpgradeId::Desk });
    assert_eq!((cost, activity::dev_cost(&s, 60)), (8, 6));
    act(&mut s, A::BuyUpgrade { upgrade: UpgradeId::Debugger });
    assert!(look(&s, Task::Gameplay).1 < build.1 && look(&s, Task::Testing).1 < test.1);
    act(&mut s, A::BuyUpgrade { upgrade: UpgradeId::Computer });
    act(&mut s, A::BuyUpgrade { upgrade: UpgradeId::Workstation });
    assert!(look(&s, Task::Story).0 > story.0);
    assert_eq!(s.money, 10_000 - 250 - 350 - 400 - 1800);
    assert!(dispatch(&mut s, A::BuyUpgrade { upgrade: UpgradeId::Desk }).is_err());
}

#[test]
fn every_bug_fixed_helps_the_score() {
    let mut s = with_project(ScopeId::Small);
    s.projects[0].quality = PerArea { story: 90.0, gameplay: 90.0, polish: 90.0 };
    let mut last = 0.0;
    for bugs in (0..=60).rev() {
        s.projects[0].bugs = f64::from(bugs);
        let score = projects::evaluate(&s.projects[0]).0;
        assert!(score > last, "{bugs} bugs");
        last = score;
    }
}

/// Put out one game with every part at `quality` and no bugs. Returns what its week will make.
fn put_out(s: &mut State, scope: ScopeId, quality: f64) -> i64 {
    if s.current_project.is_none() {
        act(s, A::CreateProject { name: "Next".into(), genre: GenreId::Mystery, premise: 0, focus: FocusId::Story, scope });
    }
    let p = s.projects.last_mut().unwrap();
    (p.quality, p.scope) = (PerArea { story: quality, gameplay: quality, polish: quality }, scope);
    let project = p.id;
    act(s, A::ReleaseGame { project });
    week(s.projects.last().unwrap())
}

#[test]
fn an_unknown_genius_does_not_get_rich() {
    let mut s = with_project(ScopeId::Ambitious);
    let first = put_out(&mut s, ScopeId::Ambitious, 100.0);
    assert!((200..500).contains(&first), "{first}");
}

#[test]
fn fame_builds_gradually() {
    for scope in [ScopeId::Tiny, ScopeId::Small, ScopeId::Ambitious] {
        let mut s = with_project(scope);
        let earned: Vec<i64> = (0..10).map(|_| put_out(&mut s, scope, 90.0)).collect();
        println!("{scope:?}: {earned:?}, popularity {}, reputation {}", s.popularity, s.reputation);
        assert!(earned.windows(2).all(|w| w[1] > w[0] * 9 / 10 && w[1] < w[0] * 19 / 10));
    }
}

/// Famous, then five stinkers, then a great game: better than the stinkers, but trust is gone.
#[test]
fn bad_games_tarnish_the_next_good_one() {
    let mut star = with_project(ScopeId::Ambitious);
    for _ in 0..8 {
        put_out(&mut star, ScopeId::Ambitious, 90.0);
    }
    let mut fallen = star.clone();
    let trusted = put_out(&mut star, ScopeId::Ambitious, 90.0);
    let stinkers: Vec<i64> = (0..5).map(|_| put_out(&mut fallen, ScopeId::Ambitious, 20.0)).collect();
    let comeback = put_out(&mut fallen, ScopeId::Ambitious, 90.0);
    println!("trusted {trusted}, stinkers {stinkers:?}, comeback {comeback}");
    assert!(stinkers.windows(2).all(|w| w[1] < w[0]));
    let last = stinkers[4];
    assert!(comeback > last * 3 / 2 && comeback < last * 4 && comeback * 2 < trusted);
}

#[test]
fn sales_arrive_over_a_week() {
    let mut s = with_project(ScopeId::Small);
    s.day.call_at = None;
    let start = s.money;
    let total = put_out(&mut s, ScopeId::Small, 80.0);
    let first = s.projects[0].release.clone().unwrap();
    assert!(s.money == start + first.money && first.money < total / 2);
    let mut away = s.clone();
    for _ in 0..SALES_DAYS {
        advance(&mut s, 1440.0);
    }
    let r = s.projects[0].release.as_ref().unwrap();
    assert!(r.coming_sales.is_empty() && r.money == total);
    leave(&mut away, 1e6);
    assert!(has_log(&away, "Your games sold"));
    assert_eq!(away.projects[0].release.as_ref().unwrap().coming_sales.len(), SALES_DAYS - 3);
}

#[test]
fn a_version_2_save_keeps_everything() {
    let text = include_str!("saves/v2.json");
    let (old, s): (serde_json::Value, _) = (serde_json::from_str(text).unwrap(), parse(text).unwrap());
    assert_eq!((s.version, s.money, s.popularity, s.reputation), (SAVE_VERSION, old["money"].as_i64().unwrap(), 10, 11));
    assert_eq!((s.xp, s.upgrades.len(), s.projects.len()), (old["xp"].as_f64().unwrap(), 1, 2));
    let r = s.projects[0].release.as_ref().unwrap();
    assert!(r.money == 840 && r.coming_sales.is_empty() && s.activity.is_some());
}
