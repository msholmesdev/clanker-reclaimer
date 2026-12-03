//! The starts: the game's own, `dive`, and the smaller ones tests and `sim`
//! begin from, named by the tuning's `start`.
//!
//! - `dive`: the sub under the barge, the relic buried in silt on the seabed
//!   under the overhang.
//! - `shaft`: the relic at the foot of the open shaft with the sub beside it, so
//!   a lift meets nothing on its way up.
//! - `drop`: the relic let go in the open shaft 15 m above the seabed.
//! - `reef`: the shallow reef of `assets/reef.map`, with no sub: the diver in
//!   the water at the barge's ladder, the relic buried on the reef.
//!
//! Every start fills some of the map's salvage places by the seed, puts a piece
//! in each of its crevices, and lays the map's silt. The relic is the kind
//! `[relic] kind` names, or one the seed picks. A map's `hook` spawn, if it has
//! one, is how deep the crane's hook hangs there.

use engine::prelude::*;
use physics::prelude::*;

use crate::dive::{Career, Dive};
use crate::diver::{DIVER_RADIUS, Diver};
use crate::sub::SUB_RADIUS;
use crate::{
    PX_PER_M, REEF, ROOM, Relic, Sub, Tuning, World, airlift, depth_of, diver, life, relic,
    salvage, sub,
};

/// The names `start` may take.
pub const NAMES: [&str; 4] = ["dive", "shaft", "drop", "reef"];

/// Pixels to rapier's meter: about the size of a body.
const PHYSICS_UNIT: f32 = 12.0;

/// The world at frame 0 of the start the tuning names.
///
/// Panics on a name that is not one of [`NAMES`].
pub fn build(seed: u64, tuning: Tuning) -> World {
    let site = if tuning.start == "reef" { REEF } else { ROOM };
    let map = Map::load::<World>(site);
    let spawn = |name: &str| match map.spawns_of(name).next() {
        Some(cell) => map.cell_rect(cell),
        None => panic!("the map `{site}` has no spawn `{name}`"),
    };
    let mut rng = Rng::new(seed);
    let kinds = &tuning.relic.kinds;
    let kind = match tuning.relic.kind.as_str() {
        "seed" if !kinds.is_empty() => kinds[rng.index(kinds.len())].clone(),
        name => match kinds.iter().find(|kind| kind.name == name) {
            Some(kind) => kind.clone(),
            None => panic!("[relic] kind = \"{name}\" is not one of [relic] kinds, nor \"seed\""),
        },
    };
    let Some(form) = relic::form(&kind.name) else {
        panic!(
            "the relic kind `{}` has no form in relic::FORMS: {:?}",
            kind.name,
            relic::FORMS.map(|form| form.name)
        );
    };
    // A relic resting on the floor of a cell.
    let resting = |cell: Rect| vec2(cell.center().x, cell.bottom() - form.h / 2.0);

    let (sub_pos, relic_pos) = match tuning.start.as_str() {
        "dive" => (spawn("sub").center(), resting(spawn("relic"))),
        "shaft" => {
            let relic = resting(spawn("shaft"));
            (relic - vec2(form.w / 2.0 + 12.0, 4.0), relic)
        }
        "drop" => {
            let relic = resting(spawn("shaft")) - vec2(0.0, 15.0 * PX_PER_M);
            (spawn("sub").center(), relic)
        }
        // The player is the diver, at the spawn `diver`.
        "reef" => (spawn("diver").center(), resting(spawn("relic"))),
        name => panic!("start = \"{name}\" is not a start; the starts are {NAMES:?}"),
    };

    let mut physics = Physics::new(PHYSICS_UNIT, Vec2::ZERO);
    physics.add_map(&map);
    let mut ids = Ids::default();
    let sub_id = ids.next_id();
    let with_sub = site == ROOM;
    if with_sub {
        physics.add(sub_id, sub::body(sub_pos, tuning.sub.mass));
    }
    let relic_id = ids.next_id();
    let spin_drag = tuning.relic.spin_drag;
    physics.add(relic_id, relic::body(form, &kind, relic_pos, spin_drag));
    let player = if with_sub { SUB_RADIUS } else { DIVER_RADIUS };
    let clear = [
        Rect::centered(relic_pos, form.w, form.h),
        Rect::centered(sub_pos, 2.0 * player, 2.0 * player),
    ];
    let silt = airlift::place(&map, &clear, &mut physics, &mut ids);

    let places: Vec<Vec2> = (map.spawns_of("salvage"))
        .map(|cell| {
            let rect = map.cell_rect(cell);
            vec2(rect.center().x, rect.bottom())
        })
        .collect();
    let mut salvage = salvage::place(&places, &tuning.salvage, &mut rng, &mut ids);
    let crevices: Vec<Vec2> = (map.spawns_of("crevice"))
        .map(|cell| {
            let rect = map.cell_rect(cell);
            vec2(rect.center().x, rect.bottom())
        })
        .collect();
    salvage.extend(salvage::place_crevices(
        &crevices,
        &tuning.salvage,
        &mut ids,
    ));
    let hook_depth =
        (map.spawns_of("hook").next()).map(|cell| depth_of(map.cell_rect(cell).center().y));
    let diver_id = ids.next_id();
    if !with_sub {
        physics.add(diver_id, diver::body(sub_pos, tuning.diver.mass));
    }
    let diver = Diver::new(diver_id, tuning.diver.tank);
    let dive = Dive::new(tuning.dive.tank);
    let mut keep_clear: Vec<Vec2> = (map.spawns_of("silt"))
        .map(|cell| map.cell_rect(cell).center())
        .collect();
    keep_clear.push(relic_pos);
    let life = life::place(&map, &tuning.life, seed, &keep_clear);

    World {
        seed,
        rng,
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
            kind: kind.name,
            condition: 100.0,
            cooldown: 0,
            jolt: 0.0,
            straining: false,
            fate: None,
        },
        bags: Vec::new(),
        crane: Default::default(),
        silt,
        airlift: Default::default(),
        salvage,
        dive,
        diver,
        hook_depth,
        career: Career::default(),
        payoff: None,
        bursts: Vec::new(),
        life,
        prev_input: Input::NONE,
        help: true,
    }
}
