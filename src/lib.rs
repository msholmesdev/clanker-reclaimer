//! Reclaimer, at M2 of `docs/design.md`: the dive loop. One room 60 m deep, a
//! sub with air, a hull rating and a hold, one relic under an overhang with a
//! lift bag to get it to the crane, small salvage on the ledges, and a barge to
//! surface at, where the dive is paid for.
//!
//! The sub, the relic and the bag are rigid bodies in `physics`, whose gravity is
//! zero: every force, weight, lift, thrust and drag, is the game's, added to a
//! body's velocity before each physics step. The modules, one a system:
//!
//! - `lift`: the pressure model, plain functions.
//! - `sub`: the sub and how input drives it.
//! - `load`: the relic, the bag, the rope between them, knocks and recovery.
//! - `salvage`: the small salvage and the sub's hold.
//! - `dive`: air, the hull, docking, the end of a dive and its payoff.
//! - `view`: the frame: the world and its lights.
//! - `hud`: the readouts, the hint and the payoff screen, drawn unlit.
//! - `scenarios`: the starts, the game's own and those tests begin from.
//! - `colors`: the palette's colors the code draws with.
//! - `tuning`: the tuning's types, a table a system.
//!
//! Its tuning is `tuning.toml`, its asset files are in `assets/`, and its tests
//! are in `tests/`. `cargo sim` runs it headless; `cargo play` opens its window.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

pub mod colors;
pub mod dive;
pub mod hud;
pub mod lift;
pub mod load;
pub mod salvage;
pub mod scenarios;
pub mod sub;
pub mod tuning;
pub mod view;

pub use dive::{Career, Dive, Ending, Payoff};
pub use load::{Bag, Relic};
pub use salvage::Salvage;
pub use sub::Sub;
pub use tuning::*;

/// Pixels to a meter of the world. The room is 60 m of water, 360 pixels.
pub const PX_PER_M: f32 = 6.0;

/// The y of the surface of the water, in pixels: the top of the map's row 4.
pub const SURFACE_Y: f32 = 32.0;

/// The map of the room, in `assets/room.map`.
pub const ROOM: &str = "room";

/// The depth in meters of a y in pixels. Negative above the surface.
pub fn depth_of(y: f32) -> f32 {
    (y - SURFACE_Y) / PX_PER_M
}

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// The sub rigged the bag to the relic.
    Rigged,
    /// The relic was knocked: its speed changed by `speed` meters a second in a
    /// step, or it met the crane that much too fast, and lost `loss` points.
    Knocked { speed: f32, loss: f32 },
    /// The crane took the relic, in this condition, on this step.
    Recovered { condition: f32, frames: u32 },
    /// The relic's condition fell to nothing.
    Destroyed { frames: u32 },
    /// The sub took a piece of small salvage into its hold.
    Collected { kind: String, value: u32 },
    /// The sub docked at the barge and the dive earned `total`.
    Surfaced { total: u32, frames: u32 },
    /// The tank ran dry and the sub was hauled up without its cargo.
    OutOfAir { frames: u32 },
    /// The hull gave way and the sub was hauled up without its cargo.
    HullBreached { frames: u32 },
}

/// What became of the relic, once its lift has ended.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Fate {
    Recovered { condition: f32, frames: u32 },
    Destroyed { frames: u32 },
}

/// What the HUD reads out, in the design's units.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Readout {
    /// Meters.
    pub sub_depth: f32,
    /// Meters, while the relic is in the water.
    pub load_depth: Option<f32>,
    /// Kilograms the bag lifts now. Zero with no bag.
    pub lift: f32,
    /// Kilograms the relic weighs in the water.
    pub weight: f32,
    /// Meters a second the relic rises; negative as it sinks.
    pub ascent_rate: f32,
    /// Points of 100.
    pub condition: f32,
    /// The shares of the tank and the hull left, from 0 to 1.
    pub air: f32,
    pub hull: f32,
    /// Pieces in the hold, and its slots.
    pub cargo: u32,
    pub slots: u32,
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    /// The seed it was made from, for `start` to begin again.
    pub seed: u64,
    pub rng: Rng,
    pub tuning: Tuning,
    /// Steps since `new`.
    pub tick: u32,
    pub map: Map,
    pub physics: Physics,
    pub ids: Ids,
    pub sub: Sub,
    pub relic: Relic,
    /// The lift bag, once rigged.
    pub bag: Option<Bag>,
    /// The small salvage still in the water.
    pub salvage: Vec<Salvage>,
    /// Air, hull and the hold.
    pub dive: Dive,
    /// What outlives the dive.
    pub career: Career,
    /// How the dive ended and what it earned, once it has.
    pub payoff: Option<Payoff>,
    /// Bubbles, for show.
    pub bursts: Vec<Burst>,
    /// The input of the last step, for `newly_pressed`.
    pub prev_input: Input,
}

impl World {
    /// What the HUD reads out.
    pub fn readout(&self) -> Readout {
        let sub_depth = self.sub_depth();
        let relic = self.physics.body(self.relic.id);
        Readout {
            sub_depth,
            load_depth: relic.map(|body| depth_of(body.pos.y)),
            lift: self.lift(),
            weight: self.tuning.relic.wet_weight,
            ascent_rate: relic.map_or(0.0, |body| -body.vel.y / PX_PER_M),
            condition: self.relic.condition,
            air: self.dive.air / self.tuning.dive.tank,
            hull: self.dive.hull / 100.0,
            cargo: self.dive.cargo.len() as u32,
            slots: self.tuning.dive.cargo,
        }
    }
}

impl Game for World {
    const NAME: &'static str = "reclaimer";
    const TITLE: &'static str = "Reclaimer";

    /// Every file in `assets/`, by its path from that folder, embedded with
    /// `include_bytes!`. A test fails on a file there that this list leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "art.sprites",
            bytes: include_bytes!("../assets/art.sprites"),
        },
        AssetFile {
            name: "room.map",
            bytes: include_bytes!("../assets/room.map"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        scenarios::build(seed, tuning)
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let pressed = input.newly_pressed(&self.prev_input);
        self.prev_input = *input;
        // Once the dive has ended, the payoff stands until `start`.
        if self.payoff.is_some() {
            if pressed.start {
                self.dive_again();
                self.prev_input = *input;
            }
            return;
        }
        self.tick += 1;
        self.bursts.retain(|burst| !burst.finished(self.tick));

        self.drive_sub(input);
        let aimed = self.work_load(input, &pressed, events);
        self.physics.step();
        self.settle_load(aimed, events);
        self.collect(events);
        self.spend(input, &pressed, events);
    }

    fn draw(&self, d: &mut DrawList) {
        view::draw(self, d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        let (cell_w, cell_h) = self.map.cell_size();
        let room = Rect::new(
            0.0,
            0.0,
            (self.map.width() * cell_w) as f32,
            (self.map.height() * cell_h) as f32,
        );
        for body in self.physics.bodies() {
            if !room.contains(body.pos) {
                return Err(format!(
                    "body {} is at {:.1},{:.1}, outside the room",
                    body.id, body.pos.x, body.pos.y
                ));
            }
        }
        if !(0.0..=100.0).contains(&self.relic.condition) {
            return Err(format!(
                "the relic's condition is {}, not from 0 to 100",
                self.relic.condition
            ));
        }
        if let Some(bag) = &self.bag {
            if bag.air < 0.0 {
                return Err(format!("the bag holds {} litres of air", bag.air));
            }
            let rope = self.tuning.bag.rope * PX_PER_M;
            let stretch = self.rope_length().unwrap_or(0.0) - rope;
            if stretch > rope {
                return Err(format!(
                    "the rope of {rope:.1} pixels is stretched by {stretch:.1}"
                ));
            }
        }
        let unknown = self.salvage.iter().find(|piece| salvage::sprite(&piece.kind).is_none());
        if let Some(piece) = unknown {
            return Err(format!(
                "salvage {} is a `{}`, which has no sprite; the kinds are {:?}",
                piece.id,
                piece.kind,
                salvage::SPRITES
            ));
        }
        let dive = &self.dive;
        if !(0.0..=self.tuning.dive.tank).contains(&dive.air) {
            return Err(format!(
                "the tank holds {} litres, not from 0 to {}",
                dive.air, self.tuning.dive.tank
            ));
        }
        if !(0.0..=100.0).contains(&dive.hull) {
            return Err(format!("the hull is at {}, not from 0 to 100", dive.hull));
        }
        if dive.cargo.len() > self.tuning.dive.cargo as usize {
            return Err(format!(
                "the hold has {} pieces in {} slots",
                dive.cargo.len(),
                self.tuning.dive.cargo
            ));
        }
        if self.payoff.is_none() && (dive.air <= 0.0 || dive.hull <= 0.0) {
            return Err(format!(
                "the dive goes on with {} litres of air and a hull of {}",
                dive.air, dive.hull
            ));
        }
        if let Some(burst) = self.bursts.iter().find(|burst| burst.finished(self.tick)) {
            return Err(format!(
                "a burst that started on step {} is finished and still in the state",
                burst.start
            ));
        }
        Ok(())
    }

    fn goals(&self, goals: &mut Goals) {
        let recovered = match self.relic.fate {
            Some(Fate::Recovered { condition, .. }) => Some(condition),
            _ => None,
        };
        let surfaced =
            (self.payoff.as_ref()).is_some_and(|payoff| payoff.ending == Ending::Surfaced);
        goals.reach("rigged", self.bag.is_some() || recovered.is_some());
        goals.reach("recovered", recovered.is_some());
        goals.reach("recovered_whole", recovered.is_some_and(|c| c >= 100.0));
        goals.reach("collected", !self.dive.cargo.is_empty());
        goals.reach("surfaced", surfaced);
        goals.reach("surfaced_with_relic", surfaced && recovered.is_some());
    }
}
