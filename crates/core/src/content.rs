//! What exists in the game: chores, food, neighbors, jobs, genres...
//! To add an item: add it to the enum list and give it a definition below it.

use serde::{Deserialize, Serialize};

/// Declares an ID enum plus `ALL`, so lists in the UI fill themselves in.
macro_rules! ids {
    ($name:ident: $($id:ident),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub enum $name { $($id),+ }
        impl $name { pub const ALL: &'static [$name] = &[$($name::$id),+]; }
    };
}

/// Which animation the UI plays. New poses need art in `ui/scene.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Pose { Dishes, Sweep, Garbage, Laundry, Eat, Rest, Sleep, Computer, Mow }

// ---------------------------------------------------------------- chores

ids!(ChoreId: Dishes, Sweep, Garbage, Laundry, Counters, Mop);
pub const FIRST_DAY_CHORES: [ChoreId; 4] = [ChoreId::Dishes, ChoreId::Sweep, ChoreId::Garbage, ChoreId::Laundry];

pub struct Chore {
    pub name: &'static str,
    pub doing: &'static str,
    pub done: &'static str,
    pub minutes: f64,
    pub energy: f64,
    pub pose: Pose,
}
impl ChoreId {
    pub fn def(self) -> Chore {
        let c = |name, doing, done, minutes, energy, pose| Chore { name, doing, done, minutes, energy, pose };
        match self {
            Self::Dishes => c("Wash the dishes", "Washing the dishes", "Finished washing the dishes.", 20.0, 6.0, Pose::Dishes),
            Self::Sweep => c("Sweep the floor", "Sweeping the floor", "Finished sweeping the floor.", 25.0, 8.0, Pose::Sweep),
            Self::Garbage => c("Take out the garbage", "Taking out the garbage", "Took out the garbage.", 10.0, 4.0, Pose::Garbage),
            Self::Laundry => c("Fold the laundry", "Folding the laundry", "Finished folding the laundry.", 30.0, 6.0, Pose::Laundry),
            Self::Counters => c("Wipe the counters", "Wiping the counters", "Wiped down the counters.", 15.0, 4.0, Pose::Dishes),
            Self::Mop => c("Mop the kitchen", "Mopping the kitchen", "Finished mopping the kitchen.", 30.0, 9.0, Pose::Sweep),
        }
    }
}

// ---------------------------------------------------------------- food

ids!(FoodId: Oatmeal, Toast, Sandwich, Meal, Candy, EnergyDrink);

/// Energy taken back some time after a junk-food boost.
pub struct Drop {
    pub name: &'static str,
    pub energy: f64,
    pub after: f64,
}
pub struct Food {
    pub name: &'static str,
    pub doing: &'static str,
    pub blurb: &'static str,
    pub price: i64,
    pub minutes: f64,
    /// Hunger removed.
    pub hunger: f64,
    pub energy: f64,
    pub drop: Option<Drop>,
    /// Added to junk-food crash risk.
    pub risk: f64,
}
impl FoodId {
    pub fn def(self) -> Food {
        let f = |name, doing, blurb, price, minutes, hunger, energy| Food { name, doing, blurb, price, minutes, hunger, energy, drop: None, risk: 0.0 };
        match self {
            // Free on purpose: the player can never be locked out of eating.
            Self::Oatmeal => f("Pantry oatmeal", "Eating oatmeal", "Free, bland, always there.", 0, 20.0, 20.0, 3.0),
            Self::Toast => f("Toast", "Eating toast", "Bread, but warm.", 1, 5.0, 15.0, 5.0),
            Self::Sandwich => f("Sandwich", "Eating a sandwich", "A respectable lunch.", 4, 10.0, 35.0, 12.0),
            Self::Meal => f("Full meal", "Eating a full meal", "There is a vegetable in it.", 9, 30.0, 65.0, 25.0),
            Self::Candy => Food {
                drop: Some(Drop { name: "Sugar drop", energy: 20.0, after: 90.0 }),
                risk: 25.0,
                ..f("Candy", "Eating candy", "A loan from your future self.", 1, 5.0, 3.0, 15.0)
            },
            Self::EnergyDrink => Food {
                drop: Some(Drop { name: "Caffeine drop", energy: 45.0, after: 180.0 }),
                risk: 40.0,
                ..f("Energy drink", "Chugging an energy drink", "The loan shark version.", 4, 5.0, 0.0, 35.0)
            },
        }
    }
}

// ---------------------------------------------------------------- neighbors

ids!(NeighborId: Alvarez, Okafor, Lindqvist, Pham);
impl NeighborId {
    pub fn name(self) -> &'static str {
        match self {
            Self::Alvarez => "Alvarez",
            Self::Okafor => "Okafor",
            Self::Lindqvist => "Lindqvist",
            Self::Pham => "Pham",
        }
    }
}

// Future jobs (raking, shovelling, dog walking, groceries) go here.
ids!(JobId: MowSmall, Mow, MowBig);
pub struct Job {
    pub name: &'static str,
    pub doing: &'static str,
    pub ask: &'static str,
    pub minutes: f64,
    pub energy: f64,
    pub pay: i64,
    pub pose: Pose,
}
impl JobId {
    pub fn def(self) -> Job {
        match self {
            Self::MowSmall => Job { name: "Mow a small lawn", doing: "Mowing the lawn", ask: "Hello! Could you come mow my lawn? It’s a small one. I can pay you $25.", minutes: 60.0, energy: 20.0, pay: 25, pose: Pose::Mow },
            Self::Mow => Job { name: "Mow a lawn", doing: "Mowing the lawn", ask: "Hello! Could you come mow my lawn? I can pay you $30.", minutes: 80.0, energy: 26.0, pay: 30, pose: Pose::Mow },
            Self::MowBig => Job { name: "Mow an overgrown yard", doing: "Mowing an overgrown yard", ask: "Hi there! My yard has become a jungle. Could you mow it? I’ll make it $40.", minutes: 120.0, energy: 36.0, pay: 40, pose: Pose::Mow },
        }
    }
}

// ---------------------------------------------------------------- game development

ids!(SoftwareId: VisionWorkspace);
pub struct Software {
    pub name: &'static str,
    pub blurb: &'static str,
    pub price: i64,
}
impl SoftwareId {
    pub fn def(self) -> Software {
        match self {
            Self::VisionWorkspace => Software { name: "Vision Workspace", blurb: "Everything you need to make text-based games: an editor, a story mapper and a very judgmental spell checker.", price: 75 },
        }
    }
}

// One-time purchases for the home setup. Effects multiply together; `effect` is shown to the player.
ids!(UpgradeId: Desk, Debugger, Computer, Workstation);
pub struct Upgrade {
    pub name: &'static str,
    pub blurb: &'static str,
    pub effect: &'static str,
    pub price: i64,
    pub needs: Option<UpgradeId>,
    /// Multiplies how fast all development goes, testing included.
    pub speed: f64,
    /// Multiplies the energy a development session costs.
    pub energy: f64,
    /// Multiplies how many new bugs your work adds.
    pub new_bugs: f64,
    /// Multiplies how fast testing (only) clears bugs.
    pub testing: f64,
}
impl UpgradeId {
    pub fn def(self) -> Upgrade {
        let u = |name, blurb, effect, price| Upgrade { name, blurb, effect, price, needs: None, speed: 1.0, energy: 1.0, new_bugs: 1.0, testing: 1.0 };
        match self {
            Self::Desk => Upgrade { energy: 0.75, ..u("Comfy chair", "Your spine sends its regards.", "Development sessions cost 25% less energy.", 250) },
            Self::Debugger => Upgrade { new_bugs: 0.7, testing: 1.4, ..u("Bug Hunter add-on", "Plugs into Vision Workspace and tuts at you.", "You add 30% fewer bugs, and testing clears them 40% faster.", 350) },
            Self::Computer => Upgrade { speed: 1.2, ..u("Better computer", "Opens the editor before you forget why you wanted it.", "All development goes 20% faster.", 400) },
            Self::Workstation => Upgrade { speed: 1.25, needs: Some(Self::Computer), ..u("Serious workstation", "The neighbors’ lights dim a little.", "All development goes another 25% faster.", 1800) },
        }
    }
}

/// Story, gameplay and polish. Also used for "how much do players care about each".
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct PerArea {
    pub story: f64,
    pub gameplay: f64,
    pub polish: f64,
}
const fn per(story: f64, gameplay: f64, polish: f64) -> PerArea {
    PerArea { story, gameplay, polish }
}
impl PerArea {
    pub fn get(&self, a: Area) -> f64 {
        match a { Area::Story => self.story, Area::Gameplay => self.gameplay, Area::Polish => self.polish }
    }
    pub fn get_mut(&mut self, a: Area) -> &mut f64 {
        match a { Area::Story => &mut self.story, Area::Gameplay => &mut self.gameplay, Area::Polish => &mut self.polish }
    }
}

ids!(Area: Story, Gameplay, Polish);
impl Area {
    pub fn name(self) -> &'static str {
        match self { Self::Story => "Story & writing", Self::Gameplay => "Gameplay", Self::Polish => "Polish" }
    }
    pub fn bugs_per_hour(self) -> f64 {
        match self { Self::Story => 0.7, Self::Gameplay => 2.0, Self::Polish => 0.3 }
    }
    /// Share of existing bugs cleaned up per hour while working on this (exponential).
    /// Dedicated testing is faster: see `TESTING_RATE`.
    pub fn bug_fix_rate(self) -> f64 {
        match self { Self::Polish => 0.2, Self::Story | Self::Gameplay => 0.0 }
    }
}

ids!(Task: Story, Gameplay, Polish, Testing);
impl Task {
    /// The area it improves. Testing improves none; it removes bugs.
    pub fn area(self) -> Option<Area> {
        match self {
            Self::Story => Some(Area::Story),
            Self::Gameplay => Some(Area::Gameplay),
            Self::Polish => Some(Area::Polish),
            Self::Testing => None,
        }
    }
    pub fn name(self) -> &'static str {
        self.area().map_or("Testing & fixes", Area::name)
    }
    pub fn doing(self) -> &'static str {
        match self { Self::Story => "Writing the story", Self::Gameplay => "Building gameplay", Self::Polish => "Polishing", Self::Testing => "Testing and fixing bugs" }
    }
}

// The `effect` texts are shown to the player: no secret combos.
ids!(GenreId: Mystery, Adventure, Horror, Comedy, SciFi);
pub struct Genre {
    pub name: &'static str,
    pub effect: &'static str,
    pub weights: PerArea,
    pub bug_forgiveness: f64,
    pub reach: f64,
    /// In order, these give a head start in story, gameplay and polish.
    pub premises: [&'static str; 3],
}
impl GenreId {
    pub fn def(self) -> Genre {
        let g = |name, effect, weights, premises| Genre { name, effect, weights, premises, bug_forgiveness: 1.0, reach: 1.0 };
        match self {
            Self::Mystery => g("Mystery", "Players care a bit more about story.", per(0.3, 0.0, 0.0),
                ["A lighthouse keeper vanishes mid-sentence", "Someone stole the town’s only clock", "Letters arrive from an empty house"]),
            Self::Adventure => g("Adventure", "Players care a bit more about gameplay.", per(0.0, 0.3, 0.0),
                ["Deliver one parcel across a broken kingdom", "An island that moves every night", "The cave is polite and wants a word"]),
            Self::Horror => g("Horror", "Players care a bit more about polish. Mood is everything.", per(0.0, 0.0, 0.3),
                ["The radio knows your name", "Your house has a second basement", "A motel with one guest too many"]),
            Self::Comedy => Genre { bug_forgiveness: 0.7, ..g("Comedy", "Players forgive bugs more easily.", per(0.0, 0.0, 0.0),
                ["A wizard stuck working in tech support", "You are the mayor. You are also a goose", "A villain with a very small budget"]) },
            Self::SciFi => Genre { reach: 1.1, ..g("Science fiction", "About 10% more people give it a look.", per(0.0, 0.0, 0.0),
                ["The ship’s computer wants to be a poet", "It’s Tuesday again. Still", "Last colonist, first contact"]) },
        }
    }
}

ids!(FocusId: Story, Choices, Puzzles, Exploration);
pub struct Focus {
    pub name: &'static str,
    pub effect: &'static str,
    pub boosts: Area,
    pub weights: PerArea,
}
impl FocusId {
    pub fn def(self) -> Focus {
        match self {
            Self::Story => Focus { name: "Story", effect: "Writing goes 25% faster. Players weigh story more.", boosts: Area::Story, weights: per(0.5, 0.0, 0.0) },
            Self::Choices => Focus { name: "Player choices", effect: "Gameplay goes 25% faster. Players weigh story and gameplay more.", boosts: Area::Gameplay, weights: per(0.3, 0.3, 0.0) },
            Self::Puzzles => Focus { name: "Puzzles", effect: "Gameplay goes 25% faster. Players weigh gameplay more.", boosts: Area::Gameplay, weights: per(0.0, 0.5, 0.0) },
            Self::Exploration => Focus { name: "Exploration", effect: "Polish goes 25% faster. Players weigh polish more.", boosts: Area::Polish, weights: per(0.0, 0.0, 0.5) },
        }
    }
}

ids!(ScopeId: Tiny, Small, Ambitious);
pub struct Scope {
    pub name: &'static str,
    pub effect: &'static str,
    /// Hours of work to bring one area to about 63% of its ceiling.
    pub hours: f64,
    pub price: i64,
    pub reach: f64,
    /// XP for releasing one, multiplied by its score out of 100.
    pub release_xp: f64,
}
impl ScopeId {
    pub fn def(self) -> Scope {
        match self {
            Self::Tiny => Scope { name: "Tiny", effect: "Quick to make well. Sells for $2.", hours: 3.0, price: 2, reach: 1.0, release_xp: 100.0 },
            Self::Small => Scope { name: "Small", effect: "About twice the work. Sells for $4.", hours: 6.0, price: 4, reach: 1.1, release_xp: 200.0 },
            Self::Ambitious => Scope { name: "Ambitious", effect: "About four times the work. Sells for $7.", hours: 12.0, price: 7, reach: 1.25, release_xp: 350.0 },
        }
    }
}
