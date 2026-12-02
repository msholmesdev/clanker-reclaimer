//! The tuning: the numbers a person tunes while watching, a table a system, in
//! the design's units. `tuning.toml` is the only place the values live.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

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
    pub airlift: AirliftTuning,
    pub dive: DiveTuning,
    pub diver: DiverTuning,
    pub salvage: SalvageTuning,
    pub life: crate::life::LifeTuning,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiverTuning {
    /// Surface litres of air in the diver's full tank.
    pub tank: f32,
    /// Litres a second the diver breathes at the surface; times the pressure
    /// at its depth.
    pub breathe: f32,
    /// Meters: deeper, the diver strains.
    pub limit: f32,
    /// Points of 100 a second the diver loses for each meter beyond its limit.
    pub strain: f32,
    /// Kilograms.
    pub mass: f32,
    /// Meters a second squared. The top speed is `thrust / drag`.
    pub thrust: f32,
    /// The share of its speed the water takes each second.
    pub drag: f32,
    /// Meters: how near the diver rigs, works a bag, hooks and fans.
    pub reach: f32,
    /// Cells of silt a second the diver fans away by hand.
    pub fan: f32,
    /// Meters from the fanned cell within which the diver's fanning stirs silt
    /// too, less to none at `fan_bite`.
    pub fan_bite: f32,
    /// Litres a second more the diver breathes while it fans, at the surface;
    /// times the pressure.
    pub fan_air: f32,
    /// Meters from the boat's hose reel within which the diver fills a bag.
    pub hose: f32,
    /// Litres a second at the bag's depth the hose fills a bag with.
    pub hose_rate: f32,
    /// How many bags the diver carries from the boat, with no sub.
    pub bags: u32,
    /// Surface litres a second into the diver's tank at the boat's ladder.
    pub refill: f32,
    /// Litres: the sub's lockout chamber, flooded to let the diver out; it
    /// costs the sub's tank this times the pressure at its depth.
    pub chamber: f32,
    /// Meters a second: the sub has to be slower than this to lock out.
    pub still: f32,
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
    /// The relic the dive holds: one of `kinds` by name, or `seed` for the one
    /// the seed picks.
    pub kind: String,
    /// Newtons per meter a second.
    pub drag_linear: f32,
    /// Newtons per meter a second, squared.
    pub drag_square: f32,
    /// The share of its spin the water takes each second.
    pub spin_drag: f32,
    /// Points of condition lost per meter a second above its `fragile_above`.
    pub loss_per_mps: f32,
    /// Points of condition lost a second while it is tilted past its `max_tilt`.
    pub tilt_loss: f32,
    pub kinds: Vec<RelicKind>,
}

/// A kind of relic. Its shape and attach points are its `relic::FORMS` entry.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RelicKind {
    /// Its form and sprite, and its name on the payoff.
    pub name: String,
    /// Kilograms: what a force has to get moving.
    pub mass: f32,
    /// Kilograms: its weight in the water, which the lift has to carry.
    pub wet_weight: f32,
    /// Meters a second: a knock that changes its speed by more harms it.
    pub fragile_above: f32,
    /// What it earns whole; less by its condition.
    pub value: u32,
    /// Radians: tilted further, it strains. None for a relic at ease at any angle.
    #[serde(default)]
    pub max_tilt: Option<f32>,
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
    /// Meters, from the attach point to the bag's middle.
    pub rope: f32,
    /// How many bags the sub carries: one an attach point at most.
    pub count: u32,
    /// Newtons per meter a second.
    pub drag_linear: f32,
    /// Newtons per meter a second, squared.
    pub drag_square: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CraneTuning {
    /// Meters: how deep the crane's hook hangs. A relic has to be brought to it.
    pub cable: f32,
    /// Meters: how near the hook the relic's middle has to be to be hooked.
    pub hook_reach: f32,
    /// Meters a second the crane winches a hooked relic up.
    pub winch: f32,
    /// Meters: a hooked relic this shallow is swung aboard.
    pub aboard: f32,
    /// Meters a second: a relic that comes aboard faster is knocked.
    pub safe_rate: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AirliftTuning {
    /// Meters from the sub's middle to the silt it clears.
    pub reach: f32,
    /// The suction gained each second `a` is held, from none to full at 1.
    pub ramp: f32,
    /// Cells of silt cleared a second at full suction.
    pub clear: f32,
    /// Meters from the nozzle's cell within which the airlift draws silt too,
    /// all of its pull there and less to none at `bite`.
    pub bite: f32,
    /// The suction above which clearing next to the relic harms it.
    pub gentle: f32,
    /// Points of condition a second at full suction next to the relic; less
    /// nearer `gentle`.
    pub harm: f32,
    /// Meters: silt this near the relic is next to it.
    pub near: f32,
    /// Litres a second from the tank at full suction.
    pub air: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiveTuning {
    /// Surface litres of air in the full tank.
    pub tank: f32,
    /// Litres a second the crew breathes.
    pub breathe: f32,
    /// Litres a second more while the sub thrusts.
    pub motor: f32,
    /// The share of the tank under which the air reads as low.
    pub low_air: f32,
    /// Meters: the hull's depth rating. Deeper, it strains.
    pub rating: f32,
    /// Points of hull a second for each meter beyond the rating.
    pub strain: f32,
    /// Slots of small salvage in the hold.
    pub cargo: u32,
    /// Meters: under the barge, this shallow, `start` ends the dive.
    pub dock_depth: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SalvageTuning {
    /// How many of the map's salvage places hold something.
    pub count: u32,
    /// Meters: a piece is worth its kind's value once more for each this deep.
    pub deep_bonus: f32,
    pub kinds: Vec<SalvageKind>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SalvageKind {
    /// Its sprite, and its name on the payoff.
    pub name: String,
    /// What it is worth at the surface.
    pub value: u32,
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
