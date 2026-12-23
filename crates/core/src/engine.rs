//! The clock. Everything that takes time goes through `pass`, live or away, so they can't disagree.
//!
//! Live: time always passes, whatever the character is doing.
//! Away: whatever the player started finishes at normal speed. After that time goes slowly, up to a
//! limit, and the character fends for themselves.

use crate::{activity, balance::*, phone, projects, state::*, util::*};

const EPS: f64 = 1e-6;

#[derive(Clone, Copy, PartialEq)]
enum Mode { Live, Away }

/// Things that happen at a moment in time. Future systems (salaries, rent, release dates, teams)
/// plug in here: add a case to `upcoming` and one to `fire`.
#[derive(Clone, Copy)]
enum Event {
    EnergyDrop(usize),
    PhoneRings,
    RingsOut,
    OfferExpires(u32),
    PromiseDue(u32),
    Sales(usize),
    NodOff,
}

/// The next event and when it's due.
fn upcoming(s: &State, mode: Mode) -> Option<(f64, Event)> {
    let mut all: Vec<(f64, Event)> = vec![];
    all.extend(s.effects.iter().enumerate().map(|(i, e)| (e.at, Event::EnergyDrop(i))));
    all.extend(s.calls.iter().map(|c| (c.expires_at, Event::OfferExpires(c.id))));
    if mode == Mode::Live {
        all.extend(s.commitments.iter().map(|c| (c.deadline, Event::PromiseDue(c.id))));
        if s.activity.is_none() {
            all.push((s.today_at(NOD_OFF_AT), Event::NodOff));
        }
    }
    all.extend(s.projects.iter().enumerate().filter_map(|(i, p)| {
        let r = p.release.as_ref().filter(|r| !r.coming_sales.is_empty())?;
        Some((r.next_sales_at, Event::Sales(i)))
    }));
    match phone::ringing(s) {
        Some(c) => all.push((c.ring_ends_at, Event::RingsOut)),
        // A call waits until the character is home, awake and not mid-bite.
        None if s.activity.as_ref().is_none_or(|a| a.kind.interruptible()) => {
            all.extend(s.day.call_at.map(|t| (t, Event::PhoneRings)));
        }
        None => {}
    }
    all.into_iter().min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Every event must use itself up, or `advance` would never move on.
fn fire(s: &mut State, event: Event, mode: Mode) {
    match event {
        Event::EnergyDrop(i) => {
            let e = s.effects.remove(i);
            s.energy = clamp100(s.energy - e.energy);
            log(s, Tone::Bad, format!("{}: −{} energy.", e.name, e.energy));
        }
        Event::PhoneRings => {
            s.day.call_at = None;
            // Nobody calls about a lawn this late.
            if s.t < s.today_at(OFFER_EXPIRES_AT - 60.0) {
                phone::place_call(s);
            }
        }
        Event::RingsOut => phone::send_to_voicemail(s, if mode == Mode::Live { Tone::Info } else { Tone::Routine }),
        Event::OfferExpires(id) => {
            s.calls.retain(|c| c.id != id);
            log(s, Tone::Routine, "A neighbor’s job offer expired.");
        }
        Event::PromiseDue(id) => phone::break_promise(s, id),
        Event::Sales(i) => projects::sell_for_a_day(s, i),
        Event::NodOff => {
            log(s, Tone::Info, "It’s 2 AM. You nodded off.");
            let _ = activity::go_to_bed(s);
        }
    }
}

/// Game minutes per real second with the app open.
pub fn rate(s: &State) -> f64 {
    s.activity.as_ref().map_or(AWAKE_RATE, |a| a.kind.rate()) * f64::from(s.speed)
}

/// Pass up to `limit` game minutes, stopping early at the next event or when the activity ends.
/// Returns how many passed.
fn pass(s: &mut State, limit: f64, mode: Mode, auto: bool) -> f64 {
    let mut minutes = limit;
    if let Some(a) = &s.activity {
        minutes = minutes.min(a.duration - a.elapsed);
    }
    if let Some((at, _)) = upcoming(s, mode) {
        minutes = minutes.min(at - s.t);
    }
    let minutes = minutes.max(0.0);
    activity::step(s, minutes);
    while let Some((_, event)) = upcoming(s, mode).filter(|(at, _)| *at <= s.t + EPS) {
        fire(s, event, mode);
    }
    if s.activity.as_ref().is_some_and(|a| a.elapsed >= a.duration - EPS) {
        activity::finish(s, auto);
    }
    minutes
}

/// Advance by some real seconds with the app open.
pub fn advance(s: &mut State, real_seconds: f64) {
    let mut left = real_seconds;
    while left > 1e-9 {
        let rate = rate(s);
        left -= pass(s, left * rate, Mode::Live, false) / rate;
    }
}

/// Catch up on some real seconds with the app closed.
pub fn advance_away(s: &mut State, real_seconds: f64) {
    let mut left = real_seconds;
    while left > 1e-9 && s.activity.is_some() {
        let rate = rate(s);
        left -= pass(s, left * rate, Mode::Away, false) / rate;
    }
    let (mut chores, money, sold) = (0, s.money, projects::total_sales(s).1);
    let mut minutes = (left * AWAY_RATE * f64::from(s.speed)).min(AWAY_MAX_MINUTES);
    while minutes > 1e-9 {
        if s.activity.is_none() {
            activity::fend_for_yourself(s);
        }
        // With nothing to do, look around again every half hour.
        let limit = if s.activity.is_none() { minutes.min(30.0) } else { minutes };
        let on_a_chore = matches!(&s.activity, Some(Activity { kind: Kind::Chore { .. }, .. }));
        minutes -= pass(s, limit, Mode::Away, true);
        chores += u32::from(on_a_chore && s.activity.is_none());
    }
    if chores > 0 {
        // Chores and sales are the only ways to earn while away.
        let earned = (s.money - money) - (projects::total_sales(s).1 - sold);
        let plural = if chores == 1 { "" } else { "s" };
        log(s, Tone::Good, format!("Did {chores} chore{plural} without you and earned ${earned}."));
    }
}

/// Catch up to a real-world time. `paused`: the player is reading a menu, which stops the clock
/// unless the character is busy. Returns the game minutes that passed if the player was away.
pub fn sync_to(s: &mut State, now_ms: f64, paused: bool) -> Option<f64> {
    // A phone clock set backwards counts as no time, not negative time.
    let seconds = ((now_ms - s.last_real) / 1000.0).max(0.0);
    s.last_real = now_ms;
    if seconds < AWAY_SECONDS {
        if s.activity.is_some() || !paused {
            advance(s, seconds);
        }
        return None;
    }
    let (start, sold) = (s.t, projects::total_sales(s));
    let known: Vec<u32> = s.calls.iter().filter(|c| c.status == CallStatus::Voicemail).map(|c| c.id).collect();
    advance_away(s, seconds);
    phone::send_to_voicemail(s, Tone::Routine);
    // Only mention voicemails that can still be answered, and add up sales instead of listing them.
    let voicemails: Vec<_> = s.calls.iter().filter(|c| !known.contains(&c.id)).map(|c| c.neighbor.name()).collect();
    for name in voicemails {
        log(s, Tone::Info, format!("{name} left you a voicemail."));
    }
    let now_sold = projects::total_sales(s);
    if now_sold.0 > sold.0 {
        log(s, Tone::Good, format!("Your games sold {} copies. Earned ${}.", now_sold.0 - sold.0, now_sold.1 - sold.1));
    }
    phone::extend_overdue(s);
    Some(s.t - start)
}
