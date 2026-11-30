//! The starts: the game's own, `dive`, and the smaller ones tests and `sim`
//! begin from, named by the tuning's `start`.
//!
//! - `dive`: the sub under the barge, the relic on the seabed under the overhang.
//! - `shaft`: the relic at the foot of the open shaft with the sub beside it, so
//!   a lift meets nothing on its way up.
//! - `drop`: the relic let go in the open shaft 15 m above the seabed.

use engine::prelude::*;
use physics::prelude::*;

use crate::load::{RELIC_H, RELIC_W, relic_body};
use crate::{PX_PER_M, ROOM, Relic, Sub, Tuning, World, sub};

/// The names `start` may take.
pub const NAMES: [&str; 3] = ["dive", "shaft", "drop"];

/// Pixels to rapier's meter: about the size of a body.
const PHYSICS_UNIT: f32 = 12.0;

/// The world at frame 0 of the start the tuning names.
///
/// Panics on a name that is not one of [`NAMES`].
pub fn build(seed: u64, tuning: Tuning) -> World {
    let map = Map::load::<World>(ROOM);
    let spawn = |name: &str| match map.spawns_of(name).next() {
        Some(cell) => map.cell_rect(cell),
        None => panic!("the map `{ROOM}` has no spawn `{name}`"),
    };
    // A relic resting on the floor of a cell.
    let resting = |cell: Rect| vec2(cell.center().x, cell.bottom() - RELIC_H / 2.0);

    let (sub_pos, relic_pos) = match tuning.start.as_str() {
        "dive" => (spawn("sub").center(), resting(spawn("relic"))),
        "shaft" => {
            let relic = resting(spawn("shaft"));
            (relic - vec2(RELIC_W / 2.0 + 12.0, 4.0), relic)
        }
        "drop" => {
            let relic = resting(spawn("shaft")) - vec2(0.0, 15.0 * PX_PER_M);
            (spawn("sub").center(), relic)
        }
        name => panic!("start = \"{name}\" is not a start; the starts are {NAMES:?}"),
    };

    let mut physics = Physics::new(PHYSICS_UNIT, Vec2::ZERO);
    physics.add_map(&map);
    let mut ids = Ids::default();
    let sub_id = ids.next_id();
    physics.add(sub_id, sub::body(sub_pos, tuning.sub.mass));
    let relic_id = ids.next_id();
    physics.add(relic_id, relic_body(relic_pos, tuning.relic.mass));

    World {
        seed,
        rng: Rng::new(seed),
        tuning,
        tick: 0,
        map,
        physics,
        ids,
        sub: Sub {
            id: sub_id,
            facing_left: false,
        },
        relic: Relic {
            id: relic_id,
            condition: 100.0,
            cooldown: 0,
            jolt: 0.0,
        },
        bag: None,
        outcome: None,
        bursts: Vec::new(),
        prev_input: Input::NONE,
    }
}
