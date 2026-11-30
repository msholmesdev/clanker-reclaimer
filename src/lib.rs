//! Reclaimer, at M1 of `docs/design.md`: the lift prototype. One room 60 m deep,
//! a sub, one relic under an overhang, and a lift bag to get it to the surface.
//!
//! The sub, the relic and the bag are rigid bodies in `physics`, whose gravity is
//! zero: every force, weight, lift, thrust and drag, is the game's, added to a
//! body's velocity before each physics step. The modules, one a system:
//!
//! - `lift`: the pressure model, plain functions.
//! - `sub`: the sub and how input drives it.
//! - `load`: the relic, the bag, the rope between them, knocks and recovery.
//! - `view`: the frame, the world, its lights and the HUD.
//! - `scenarios`: the starts, the game's own and those tests begin from.
//! - `colors`: the palette's colors the code draws with.
//!
//! Its tuning is `tuning.toml`, its asset files are in `assets/`, and its tests
//! are in `tests/`. `cargo sim` runs it headless; `cargo play` opens its window.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

pub mod colors;
pub mod lift;
pub mod load;
pub mod scenarios;
pub mod sub;
pub mod view;

pub use load::{Bag, Relic};
pub use sub::Sub;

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

/// The numbers a person tunes while watching.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// Where the game starts: `dive`, or a scenario of `scenarios`.
    pub start: String,
    pub water: WaterTuning,
    pub sub: SubTuning,
    pub relic: RelicTuning,
    pub bag: BagTuning,
    pub crane: CraneTuning,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaterTuning {
    /// Meters a second squared.
    pub gravity: f32,
    /// The light that reaches the seabed. It is white at the surface.
    pub ambient_deep: Color,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubTuning {
    /// Kilograms.
    pub mass: f32,
    /// Meters a second squared. The top speed is `thrust / drag`.
    pub thrust: f32,
    /// The share of its speed the water takes each second.
    pub drag: f32,
    /// Meters: how near the sub rigs the relic and works the bag.
    pub reach: f32,
    /// Pixels.
    pub lamp_radius: f32,
    /// Radians.
    pub lamp_half_angle: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelicTuning {
    /// Kilograms: what a force has to get moving.
    pub mass: f32,
    /// Kilograms: its weight in the water, which the lift has to carry.
    pub wet_weight: f32,
    /// Newtons per meter a second.
    pub drag_linear: f32,
    /// Newtons per meter a second, squared.
    pub drag_square: f32,
    /// Meters a second: a knock that changes its speed by more harms it.
    pub fragile_above: f32,
    /// Points of condition lost per meter a second above `fragile_above`.
    pub loss_per_mps: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BagTuning {
    /// Kilograms.
    pub mass: f32,
    /// Kilograms of lift the empty bag has, so it stands above the relic.
    pub base_lift: f32,
    /// Litres: the most it holds. Air beyond it spills.
    pub v_max: f32,
    /// Litres a second at the bag's depth, while `a` is held.
    pub fill_rate: f32,
    /// Litres a second at the bag's depth, while `b` is held.
    pub vent_rate: f32,
    /// Meters, from the relic's middle to the bag's.
    pub rope: f32,
    /// Newtons per meter a second.
    pub drag_linear: f32,
    /// Newtons per meter a second, squared.
    pub drag_square: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraneTuning {
    /// Meters: the crane takes the relic when it is this shallow.
    pub reach: f32,
    /// Meters a second: a relic that arrives faster is knocked by the rest.
    pub safe_rate: f32,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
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
}

/// How a lift ended.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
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
    /// How the lift ended, once it has.
    pub outcome: Option<Outcome>,
    /// Bubbles, for show.
    pub bursts: Vec<Burst>,
    /// The input of the last step, for `newly_pressed`.
    pub prev_input: Input,
}

impl World {
    /// What the HUD reads out.
    pub fn readout(&self) -> Readout {
        let sub_depth = (self.physics.body(self.sub.id)).map_or(0.0, |body| depth_of(body.pos.y));
        let relic = self.physics.body(self.relic.id);
        Readout {
            sub_depth,
            load_depth: relic.map(|body| depth_of(body.pos.y)),
            lift: self.lift(),
            weight: self.tuning.relic.wet_weight,
            ascent_rate: relic.map_or(0.0, |body| -body.vel.y / PX_PER_M),
            condition: self.relic.condition,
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
        if self.outcome.is_some() && pressed.start {
            *self = World::new(self.seed, self.tuning.clone());
            self.prev_input = *input;
            return;
        }
        self.prev_input = *input;
        self.tick += 1;
        self.bursts.retain(|burst| !burst.finished(self.tick));

        self.drive_sub(input);
        let aimed = self.work_load(input, &pressed, events);
        self.physics.step();
        self.settle_load(aimed, events);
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
        if let Some(burst) = self.bursts.iter().find(|burst| burst.finished(self.tick)) {
            return Err(format!(
                "a burst that started on step {} is finished and still in the state",
                burst.start
            ));
        }
        Ok(())
    }

    fn goals(&self, goals: &mut Goals) {
        let recovered = match self.outcome {
            Some(Outcome::Recovered { condition, .. }) => Some(condition),
            _ => None,
        };
        goals.reach("rigged", self.bag.is_some() || recovered.is_some());
        goals.reach("recovered", recovered.is_some());
        goals.reach("recovered_whole", recovered.is_some_and(|c| c >= 100.0));
    }
}
