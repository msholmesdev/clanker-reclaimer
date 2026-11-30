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
    pub dive: DiveTuning,
    pub salvage: SalvageTuning,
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
    /// What it earns whole; less by its condition.
    pub value: u32,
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

