//! Short reviews drawn from what is actually good and bad about the game.

use crate::{content::*, state::*, util::*};

fn praise(a: Area) -> &'static [&'static str] {
    match a {
        Area::Story => &["The story was interesting from the first line.", "Whoever wrote this can really write.", "I missed my bus stop because of the ending."],
        Area::Gameplay => &["The choices were fun and meaningful.", "I kept trying things and the game kept answering.", "Really satisfying to play for something made of words."],
        Area::Polish => &["So much care in the little details.", "It feels finished, which is rarer than you’d think.", "Great mood from start to finish."],
    }
}
fn complaint(a: Area) -> &'static [&'static str] {
    match a {
        Area::Story => &["The story never really went anywhere.", "The writing could use another draft. Or two."],
        Area::Gameplay => &["There wasn’t much to actually do.", "My choices didn’t seem to matter."],
        Area::Polish => &["It felt rough around the edges.", "It needed a bit more time in the oven."],
    }
}
const NAMES: [&str; 8] = ["dialup_dana", "textparser99", "goNorth", "inventoryfull", "cursorblink", "savescummer", "typo_hunter", "grue_adjacent"];

/// (strongest, weakest)
pub fn extremes(p: &Project) -> (Area, Area) {
    let mut ranked = Area::ALL.to_vec();
    ranked.sort_by(|a, b| p.quality.get(*b).total_cmp(&p.quality.get(*a)));
    (ranked[0], ranked[2])
}

pub fn write(s: &mut State, p: &Project, score: f64) -> Vec<Review> {
    let (best, worst) = extremes(p);
    let liked = if p.quality.get(best) >= 45.0 { pick(s, praise(best)) } else { "There’s an idea in here somewhere." };
    let first = match p.bugs.round() as i64 {
        0..=2 => format!("{liked} It ran without a hitch, too."),
        3..=7 => format!("{liked} But I ran into several bugs."),
        _ => format!("{liked} But I ran into bug after bug."),
    };
    let second = if p.quality.get(worst) < 45.0 {
        pick(s, complaint(worst)).to_owned()
    } else {
        format!("Even the weakest part, the {}, holds up.", worst.name().to_lowercase())
    };
    let size = match p.scope {
        ScopeId::Tiny => "A short one, but that suits it.",
        ScopeId::Small => "Just the right length for an evening.",
        ScopeId::Ambitious => "There’s a surprising amount of game here.",
    };
    let third = if score >= 50.0 {
        format!("{size} I’d play the next one.")
    } else if score >= 30.0 {
        format!("{size} Not quite there, but I’m curious what’s next.")
    } else {
        format!("I wanted to like this. ${} was a bit much.", p.scope.def().price)
    };
    let start = (random(s) * NAMES.len() as f64) as usize;
    [(first, 0), (second, -1), (third, 1)]
        .into_iter()
        .enumerate()
        .map(|(i, (text, nudge))| Review {
            name: NAMES[(start + i) % NAMES.len()].into(),
            stars: ((score / 18.0).round() as i64 + nudge).clamp(1, 5),
            text,
        })
        .collect()
}
