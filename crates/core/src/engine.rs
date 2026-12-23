//! The clock. Live ticks and offline catch-up both go through `advance`, so they can't disagree.
//! Time only passes while an activity is running.

use crate::{activity, balance::*, phone, state::*, util::*};

const EPS: f64 = 1e-6;

/// Things that happen at a moment in time. Future systems (salaries, rent, release dates, teams)
/// plug in here: add a case to `upcoming` and one to `fire`.
#[derive(Clone, Copy)]
enum Event {
    EnergyDrop(usize),
    PhoneRings,
    RingsOut,
    OfferExpires(u32),
    PromiseDue(u32),
}

/// The next event and when it's due.
fn upcoming(s: &State) -> Option<(f64, Event)> {
    let mut all: Vec<(f64, Event)> = vec![];
    all.extend(s.effects.iter().enumerate().map(|(i, e)| (e.at, Event::EnergyDrop(i))));
    all.extend(s.calls.iter().map(|c| (c.expires_at, Event::OfferExpires(c.id))));
    all.extend(s.commitments.iter().map(|c| (c.deadline, Event::PromiseDue(c.id))));
    match phone::ringing(s) {
        Some(c) => all.push((c.ring_ends_at, Event::RingsOut)),
        // A call waits until the character is home, awake and not mid-bite.
        None if s.activity.as_ref().is_some_and(|a| a.kind.interruptible()) => {
            all.extend(s.day.call_at.map(|t| (t, Event::PhoneRings)));
        }
        None => {}
    }
    all.into_iter().min_by(|a, b| a.0.total_cmp(&b.0))
}

/// Every event must use itself up, or `advance` would never move on.
fn fire(s: &mut State, event: Event) {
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
        Event::RingsOut => phone::send_to_voicemail(s),
        Event::OfferExpires(id) => {
            s.calls.retain(|c| c.id != id);
            log(s, Tone::Info, "A neighbor’s job offer expired.");
        }
        Event::PromiseDue(id) => phone::break_promise(s, id),
    }
}

/// Game minutes per real second right now. Zero when nothing is going on.
pub fn rate(s: &State) -> f64 {
    s.activity.as_ref().map_or(0.0, |a| a.kind.rate() * f64::from(s.speed))
}

/// Advance by some real seconds. Stops when the character runs out of things to do.
pub fn advance(s: &mut State, real_seconds: f64) {
    let mut left = real_seconds;
    while left > 1e-9 {
        let Some(a) = &s.activity else { break };
        let rate = rate(s);
        let mut minutes = (left * rate).min(a.duration - a.elapsed);
        if let Some((at, _)) = upcoming(s) {
            minutes = minutes.min(at - s.t);
        }
        let minutes = minutes.max(0.0);
        activity::step(s, minutes);
        left -= minutes / rate;
        while let Some((_, event)) = upcoming(s).filter(|(at, _)| *at <= s.t + EPS) {
            fire(s, event);
        }
        if s.activity.as_ref().is_some_and(|a| a.elapsed >= a.duration - EPS) {
            activity::finish(s);
        }
    }
}

/// Catch up to a real-world time. Returns true if the player had been away.
pub fn sync_to(s: &mut State, now_ms: f64) -> bool {
    // A phone clock set backwards counts as no time, not negative time.
    let seconds = ((now_ms - s.last_real) / 1000.0).max(0.0);
    s.last_real = now_ms;
    advance(s, seconds);
    let away = seconds >= AWAY_SECONDS;
    if away {
        phone::send_to_voicemail(s);
    }
    away
}
