//! Reclaimer, at M4 of `docs/design.md`: the diver. One room 60 m deep, a sub
//! with air, a hull rating and a hold, one relic of three kinds buried in silt
//! under an overhang, an airlift to dig it out, lift bags rigged to its attach
//! points to raise it to the crane's hook, small salvage on the ledges, and a
//! barge to surface at, where the dive is paid for. The sub's pilot locks out
//! as a diver; and a shallow reef, the `reef` start, is worked by the diver
//! alone from the barge, with no sub.
//!
//! The sub, the relic and the bags are rigid bodies in `physics`, whose gravity
//! is zero: every force, weight, lift, thrust and drag, is the game's, added to
//! a body's velocity before each physics step. The modules, one a system:
//!
//! - `lift`: the pressure model, plain functions.
//! - `sub`: the sub and how input drives it.
//! - `relic`: the relic's kinds and forms, knocks, tilt and its fate.
//! - `load`: the bags, the ropes, and what the sub's buttons work on.
//! - `crane`: the hook, the winch, and the relic swung aboard.
//! - `airlift`: the silt and the airlift that clears it.
//! - `salvage`: the small salvage and the sub's hold.
//! - `dive`: air, the hull, docking, the end of a dive and its payoff.
//! - `diver`: the diver, its tank, the lockout, the ladder and the hose.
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

pub mod airlift;
pub mod colors;
pub mod crane;
pub mod dive;
pub mod diver;
pub mod hud;
pub mod life;
pub mod lift;
pub mod load;
pub mod relic;
pub mod salvage;
pub mod scenarios;
pub mod sea;
pub mod sub;
pub mod tuning;
pub mod view;

pub use airlift::{Airlift, Silt};
pub use crane::Crane;
pub use dive::{Career, Dive, Ending, Payoff};
pub use diver::Diver;
pub use load::{Bag, Work};
pub use relic::Relic;
pub use salvage::Salvage;
pub use sub::Sub;
pub use tuning::*;

/// Pixels to a meter of the world. The room is 60 m of water, 360 pixels.
pub const PX_PER_M: f32 = 6.0;

/// The y of the surface of the water, in pixels: the top of the map's row 4.
pub const SURFACE_Y: f32 = 32.0;

/// The map of the room, in `assets/room.map`.
pub const ROOM: &str = "room";

/// The map of the shallow reef the diver works from the barge, in `assets/reef.map`.
pub const REEF: &str = "reef";

/// The depth in meters of a y in pixels. Negative above the surface.
pub fn depth_of(y: f32) -> f32 {
    (y - SURFACE_Y) / PX_PER_M
}

/// A fact the game emits during a step.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// The sub rigged a bag to the relic's attach point.
    Rigged { point: usize },
    /// The airlift cleared a cell of silt.
    Cleared,
    /// A bag broke the surface, tipped and lost its air.
    Broached,
    /// The sub hooked the crane to the relic, and took its bags back.
    Hooked,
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
    /// The diver strained too deep and was hauled up without the cargo.
    Blackout { frames: u32 },
    /// The diver left the sub through its lockout.
    LockedOut,
    /// The diver came back into the sub, and its tank was filled.
    LockedIn,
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
    /// Meters: the diver's while it is out, else the sub's.
    pub depth: f32,
    /// Meters, while the relic is in the water.
    pub load_depth: Option<f32>,
    /// Kilograms the bags lift now. Zero with none.
    pub lift: f32,
    /// Kilograms the relic weighs in the water.
    pub weight: f32,
    /// Meters a second the relic rises; negative as it sinks.
    pub ascent_rate: f32,
    /// Points of 100.
    pub condition: f32,
    /// Radians from level, for a relic that has to be kept level.
    pub tilt: Option<f32>,
    /// Bags rigged, and the bags the sub carries.
    pub bags: u32,
    pub bag_slots: u32,
    /// The airlift's suction, from 0 to 1.
    pub suction: f32,
    /// The shares of the tank and the hull left, from 0 to 1.
    pub air: f32,
    pub hull: f32,
    /// The shares of the diver's tank and of what it can bear left, from 0 to
    /// 1, while it is out.
    pub diver_air: Option<f32>,
    pub diver_health: Option<f32>,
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
    /// The lift bags rigged to it.
    pub bags: Vec<Bag>,
    /// The crane's hook and cable.
    pub crane: Crane,
    /// The silt still in the water.
    pub silt: Vec<Silt>,
    pub airlift: Airlift,
    /// The small salvage still in the water.
    pub salvage: Vec<Salvage>,
    /// Air, hull and the hold.
    pub dive: Dive,
    /// The diver, in the water or in the sub.
    pub diver: Diver,
    /// Meters: how deep the crane's hook hangs at this site, if its map says;
    /// else the tuning's `crane.cable`.
    pub hook_depth: Option<f32>,
    /// What outlives the dive.
    pub career: Career,
    /// How the dive ended and what it earned, once it has.
    pub payoff: Option<Payoff>,
    /// Bubbles, for show.
    pub bursts: Vec<Burst>,
    /// Fish, kelp and jellyfish, for show.
    pub life: life::Life,
    /// The input of the last step, for `newly_pressed`.
    pub prev_input: Input,
    /// Whether the controls' panel is up: at the start of the first dive, and
    /// on a press of `start` that does nothing else. Any button closes it.
    pub help: bool,
}

impl World {
    /// What the HUD reads out.
    pub fn readout(&self) -> Readout {
        let sub_depth = self.sub_depth();
        let relic = self.physics.body(self.relic.id);
        Readout {
            sub_depth,
            depth: self.player_depth(),
            load_depth: relic.map(|body| depth_of(body.pos.y)),
            lift: self.lift(),
            weight: self.relic_kind().wet_weight,
            ascent_rate: relic.map_or(0.0, |body| -body.vel.y / PX_PER_M),
            condition: self.relic.condition,
            tilt: (self.relic_kind().max_tilt)
                .and_then(|_| relic.map(|body| relic::tilt(body.angle))),
            bags: self.bags.len() as u32,
            bag_slots: self.bag_count(),
            suction: self.airlift.suction,
            air: self.dive.air / self.tuning.dive.tank,
            hull: self.dive.hull / 100.0,
            diver_air: (self.diver_out()).then(|| self.diver.air / self.tuning.diver.tank),
            diver_health: (self.diver_out()).then_some(self.diver.health / 100.0),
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
        AssetFile {
            name: "reef.map",
            bytes: include_bytes!("../assets/reef.map"),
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
        // A press closes the controls' panel, and does what it does as well.
        let closed = self.help && pressed != Input::NONE;
        if closed {
            self.help = false;
        }

        // While the diver is out the arrows swim it, and the sub, parked, drifts.
        if self.diver_out() {
            self.drive_sub(&Input::NONE);
            self.drive_diver(input);
        } else {
            self.drive_sub(input);
        }
        let work = self.work();
        self.use_airlift(input, work, events);
        self.fan(input, work, events);
        let aimed = self.work_load(input, &pressed, work, events);
        self.physics.step();
        self.settle_load(aimed, events);
        self.collect(events);
        let mut pressed = pressed;
        if self.lock(&pressed, events) {
            pressed.start = false;
        }
        // `start` ends the dive only docked, so pressed anywhere else it does
        // nothing but bring up the controls.
        if pressed.start && !self.docked() {
            self.help = !closed;
            pressed.start = false;
        }
        self.spend(input, &pressed, events);
        self.swim();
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
        if let Some(kind) = relic::form(&self.relic.kind) {
            let named = (self.tuning.relic.kinds.iter()).any(|tuned| tuned.name == kind.name);
            if !named {
                return Err(format!(
                    "the relic is a `{}`, which [relic] kinds lacks",
                    kind.name
                ));
            }
        } else {
            return Err(format!(
                "the relic is a `{}`, which has no form; the forms are {:?}",
                self.relic.kind,
                relic::FORMS.map(|form| form.name)
            ));
        }
        if self.bags.len() as u32 > self.bag_count() {
            return Err(format!(
                "{} bags are rigged and there are {}",
                self.bags.len(),
                self.bag_count()
            ));
        }
        let points = self.relic_form().points.len();
        let rope = self.tuning.bag.rope * PX_PER_M;
        for (index, bag) in self.bags.iter().enumerate() {
            if bag.air < 0.0 {
                return Err(format!("bag {} holds {} litres of air", bag.id, bag.air));
            }
            if bag.point >= points
                || self.bags[..index]
                    .iter()
                    .any(|other| other.point == bag.point)
            {
                return Err(format!(
                    "bag {} is rigged to point {} of {points}",
                    bag.id, bag.point
                ));
            }
            if self.physics.body(bag.id).is_none() {
                return Err(format!("bag {} has no body", bag.id));
            }
            let stretch = self.rope_length(bag).unwrap_or(0.0) - rope;
            if stretch > rope {
                return Err(format!(
                    "the rope of {rope:.1} pixels to bag {} is stretched by {stretch:.1}",
                    bag.id
                ));
            }
        }
        if self.crane.hooked && (self.relic.fate.is_some() || !self.bags.is_empty()) {
            return Err(format!(
                "the crane is hooked with the relic's fate {:?} and {} bags",
                self.relic.fate,
                self.bags.len()
            ));
        }
        if let Some(silt) = (self.silt.iter()).find(|silt| self.physics.body(silt.id).is_none()) {
            return Err(format!("silt {} has no body", silt.id));
        }
        if let Some(silt) = (self.silt.iter()).find(|silt| !(0.0..=1.0).contains(&silt.left)) {
            return Err(format!("silt {} has {} of it left", silt.id, silt.left));
        }
        if !(0.0..=1.0).contains(&self.airlift.suction) {
            return Err(format!("the airlift's suction is {}", self.airlift.suction));
        }
        let unknown = self
            .salvage
            .iter()
            .find(|piece| salvage::sprite(&piece.kind).is_none());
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
        let diver = &self.diver;
        if !(0.0..=self.tuning.diver.tank).contains(&diver.air) {
            return Err(format!(
                "the diver's tank holds {} litres, not from 0 to {}",
                diver.air, self.tuning.diver.tank
            ));
        }
        if !(0.0..=100.0).contains(&diver.health) {
            return Err(format!(
                "the diver is at {}, not from 0 to 100",
                diver.health
            ));
        }
        if !self.has_sub() && !self.diver_out() {
            return Err("there is no sub and the diver is not in the water".into());
        }
        if self.payoff.is_none() && self.diver_out() && (diver.air <= 0.0 || diver.health <= 0.0) {
            return Err(format!(
                "the dive goes on with the diver's {} litres and {} points",
                diver.air, diver.health
            ));
        }
        if self.payoff.is_none() && (dive.air <= 0.0 || dive.hull <= 0.0) {
            return Err(format!(
                "the dive goes on with {} litres of air and a hull of {}",
                dive.air, dive.hull
            ));
        }
        let lost = (self.life.fish.iter()).position(|fish| {
            !(fish.pos.x.is_finite() && fish.pos.y.is_finite())
                || !room.contains(fish.pos)
                || fish.school as usize >= self.life.schools.len()
        });
        if let Some(index) = lost {
            return Err(format!(
                "fish {index} is at {:?}, out of the room or of its school",
                self.life.fish[index].pos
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
        let dug = (0..self.relic_form().points.len()).any(|index| !self.covered(index));
        goals.reach("dug", dug || recovered.is_some());
        goals.reach(
            "rigged",
            !self.bags.is_empty() || self.crane.hooked || recovered.is_some(),
        );
        goals.reach("hooked", self.crane.hooked || recovered.is_some());
        goals.reach("recovered", recovered.is_some());
        goals.reach("recovered_whole", recovered.is_some_and(|c| c >= 100.0));
        goals.reach("collected", !self.dive.cargo.is_empty());
        goals.reach("surfaced", surfaced);
        goals.reach("surfaced_with_relic", surfaced && recovered.is_some());
    }
}
