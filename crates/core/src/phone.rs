//! Neighbor calls, voicemails and promises.

use crate::{activity, balance::*, content::*, state::*, util::*, Outcome};

pub fn ringing(s: &State) -> Option<&Call> {
    s.calls.iter().find(|c| c.status == CallStatus::Ringing)
}
fn find(s: &State, id: u32) -> Result<Call, String> {
    s.calls.iter().find(|c| c.id == id).cloned().ok_or_else(|| "That offer is gone.".into())
}
fn remove(s: &mut State, id: u32) {
    s.calls.retain(|c| c.id != id);
}

pub fn place_call(s: &mut State) {
    let (job, neighbor) = (pick(s, JobId::ALL), pick(s, NeighborId::ALL));
    let call = Call {
        id: new_id(s),
        job,
        neighbor,
        status: CallStatus::Ringing,
        ring_ends_at: s.t + RING_MINUTES,
        expires_at: s.today_at(OFFER_EXPIRES_AT),
    };
    s.calls.push(call);
}

/// Calls nobody dealt with become voicemails: when one rings out, or when the player leaves the app.
pub fn send_to_voicemail(s: &mut State, tone: Tone) {
    let mut from = vec![];
    for c in s.calls.iter_mut().filter(|c| c.status != CallStatus::Voicemail) {
        c.status = CallStatus::Voicemail;
        from.push(c.neighbor.name());
    }
    for name in from {
        log(s, tone, format!("{name} left you a voicemail."));
    }
}

pub fn answer(s: &mut State, id: u32) -> Outcome {
    let call = s.calls.iter_mut().find(|c| c.id == id).ok_or("They hung up.")?;
    if call.status == CallStatus::Ringing {
        call.status = CallStatus::Answered;
    }
    Ok(())
}
pub fn accept_now(s: &mut State, id: u32) -> Outcome {
    let c = find(s, id)?;
    activity::start_job(s, c.job, c.neighbor)?;
    remove(s, id);
    Ok(())
}
pub fn decline(s: &mut State, id: u32) -> Outcome {
    let c = find(s, id)?;
    remove(s, id);
    log(s, Tone::Info, format!("Told {} no. No hard feelings.", c.neighbor.name()));
    Ok(())
}

pub fn later_deadline(s: &State) -> f64 {
    s.today_at(DAY + LATER_DEADLINE_AT)
}
/// None: the option doesn't exist, because the chores list hasn't been started.
/// Some(Err): it exists, but neighbors have stopped believing it.
pub fn later_option(s: &State) -> Option<Outcome> {
    s.day.chores_started.then(|| {
        if s.goodwill < GOODWILL_FOR_LATER {
            Err("You’ve broken a few promises. Finish a job to earn this back.".into())
        } else {
            Ok(())
        }
    })
}
pub fn promise_later(s: &mut State, id: u32) -> Outcome {
    let c = find(s, id)?;
    later_option(s).unwrap_or_else(|| Err("You haven’t started your chores.".into()))?;
    let deadline = later_deadline(s);
    remove(s, id);
    s.commitments.push(Commitment { id, job: c.job, neighbor: c.neighbor, deadline });
    let when = when(s, deadline);
    log(s, Tone::Info, format!("Promised {} you’d start by {when}.", c.neighbor.name()));
    Ok(())
}
pub fn start_promised(s: &mut State, id: u32) -> Outcome {
    let c = s.commitments.iter().find(|c| c.id == id).cloned().ok_or("That promise is no longer open.")?;
    activity::start_job(s, c.job, c.neighbor)?;
    s.commitments.retain(|c| c.id != id);
    Ok(())
}
/// Neighbors don't hold it against you that the app was closed: overdue promises get more time.
pub fn extend_overdue(s: &mut State) {
    let day = if s.t < s.today_at(12.0 * 60.0) { 0.0 } else { DAY };
    let fresh = s.today_at(day + LATER_DEADLINE_AT);
    let now = s.t;
    let mut waiting = vec![];
    for c in s.commitments.iter_mut().filter(|c| c.deadline <= now + 60.0) {
        c.deadline = fresh;
        waiting.push(c.neighbor.name());
    }
    for name in waiting {
        let when = when(s, fresh);
        log(s, Tone::Info, format!("{name} is still waiting for you. Start by {when}."));
    }
}
pub fn break_promise(s: &mut State, id: u32) {
    let Some(i) = s.commitments.iter().position(|c| c.id == id) else { return };
    let c = s.commitments.remove(i);
    s.goodwill = s.goodwill.saturating_sub(1);
    log(s, Tone::Bad, format!("Broke your promise to {}.", c.neighbor.name()));
}
