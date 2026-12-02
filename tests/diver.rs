//! The diver: its tank and its breath by depth, its limit, the ladder and the
//! hose from the boat, fanning silt by hand, the sub's lockout, and the crevice
//! only it can reach.

mod common;

use common::{
    clear_silt, dial, diver_pos, drive, hud_text, put_diver, put_sub, tuning, with_relic,
};
use engine::prelude::*;
use reclaimer::dive::{BARGE, y_of};
use reclaimer::lift::pressure;
use reclaimer::{Ending, Event, Work, World, diver, hud};

/// Open water over the reef's flat, away from the ladder and the mound.
const REEF_X: f32 = 160.0;

fn reef() -> World {
    World::new(1, tuning("reef"))
}

#[test]
fn the_reef_starts_with_the_diver_at_the_ladder_and_no_sub() {
    let world = reef();
    assert!(!world.has_sub());
    assert!(world.diver_out());
    assert!(world.at_ladder() && world.docked());
    assert_eq!(world.diver.air, world.tuning.diver.tank);
    assert_eq!(world.bag_count(), world.tuning.diver.bags);
    assert!(hud_text(&world).contains(&"ENTER: CLIMB ABOARD, SELL".to_string()));
    // Its dials are the diver's, not the sub's.
    assert!(dial(&world, hud::DIVER_AIR).is_some());
    assert!(dial(&world, hud::DIVER_HEALTH).is_some());
    assert!(dial(&world, hud::AIR).is_none());
}

#[test]
fn the_ladder_is_at_the_boat_s_bow_not_all_along_it() {
    let mut world = reef();
    let surface = reclaimer::SURFACE_Y + 1.0;
    put_diver(&mut world, vec2(diver::LADDER.x, surface));
    assert!(world.at_ladder());
    // Under the boat's stern, at the surface, there is no ladder to climb.
    put_diver(&mut world, vec2(BARGE.right() - 4.0, surface));
    assert!(!world.at_ladder() && !world.docked());
    // Nor at the ladder's foot well under the water.
    put_diver(&mut world, vec2(diver::LADDER.x, y_of(3.0)));
    assert!(!world.at_ladder());
}

#[test]
fn the_reef_s_hook_hangs_where_its_map_says() {
    let world = reef();
    assert!(
        (world.hook_depth() - 26.0 / 3.0).abs() < 0.01,
        "{}",
        world.hook_depth()
    );
    let room = World::new(1, tuning("dive"));
    assert_eq!(room.hook_depth(), room.tuning.crane.cable);
}

#[test]
fn the_diver_swims_and_floats_at_the_surface() {
    let mut world = reef();
    let start = diver_pos(&world);
    drive(&mut world, "right+down:120");
    let moved = diver_pos(&world) - start;
    assert!(moved.x > 15.0 && moved.y > 15.0, "{moved:?}");
    // Its top speed is its thrust over its drag.
    let body = world.physics.body(world.diver.id).expect("the diver");
    let top = world.tuning.diver.thrust / world.tuning.diver.drag * 6.0;
    assert!(body.vel.length() <= top * 1.01, "{:?}", body.vel);

    // Let go at the surface, it stays there.
    put_diver(&mut world, vec2(REEF_X, y_of(0.3)));
    drive(&mut world, "wait:120");
    let depth = world.diver_depth().expect("out");
    assert!(depth.abs() < 1.0, "{depth}");
}

#[test]
fn the_diver_breathes_faster_the_deeper_it_is() {
    let spent = |depth: f32| {
        let mut world = reef();
        put_diver(&mut world, vec2(REEF_X, y_of(depth)));
        let before = world.diver.air;
        drive(&mut world, "wait:120");
        before - world.diver.air
    };
    let (shallow, deep) = (spent(2.0), spent(18.0));
    let expected = pressure(18.0) / pressure(2.0);
    assert!(
        (deep / shallow - expected).abs() < 0.1,
        "at 2 m {shallow} litres, at 18 m {deep}"
    );
    // Two seconds at 2 m: its breath at the surface times the pressure there.
    let litres = 2.0 * reef().tuning.diver.breathe * pressure(2.0);
    assert!((shallow - litres).abs() < 0.5, "{shallow} for {litres}");
}

#[test]
fn its_tank_fills_at_the_ladder_and_start_there_ends_the_dive() {
    let mut world = reef();
    world.diver.air = 100.0;
    drive(&mut world, "wait:30");
    assert!(world.diver.air > 200.0, "{}", world.diver.air);

    let events = drive(&mut world, "start wait:1");
    assert!(
        matches!(events.as_slice(), [Event::Surfaced { .. }]),
        "{events:?}"
    );
    assert_eq!(
        world.payoff.as_ref().expect("a payoff").ending,
        Ending::Surfaced
    );
}

#[test]
fn too_deep_the_diver_strains_and_blacks_out() {
    let mut tight = tuning("reef");
    tight.diver.limit = 5.0;
    let mut world = World::new(1, tight);
    put_diver(&mut world, vec2(REEF_X, y_of(15.0)));
    drive(&mut world, "wait:30");
    assert!(world.diver_straining());
    assert!(world.diver.health < 100.0);
    assert!(hud_text(&world).contains(&"TOO DEEP: THE DIVER STRAINS".to_string()));
    let events = drive(&mut world, "wait:600");
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Blackout { .. })),
        "{events:?}"
    );
    assert_eq!(
        world.payoff.as_ref().expect("a payoff").ending,
        Ending::Blackout
    );
}

#[test]
fn out_of_air_the_diver_is_hauled_up() {
    let mut world = reef();
    put_diver(&mut world, vec2(REEF_X, y_of(10.0)));
    world.diver.air = 5.0;
    let events = drive(&mut world, "wait:120");
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::OutOfAir { .. })),
        "{events:?}"
    );
}

#[test]
fn a_bag_fills_only_within_the_hose_s_reach() {
    let mut world = reef();
    clear_silt(&mut world);
    let at = world.attach_point(0).expect("a point");
    put_diver(&mut world, at + vec2(-12.0, -6.0));
    let events = drive(&mut world, "a wait:1");
    assert_eq!(events, [Event::Rigged { point: 0 }]);

    let bag = world.physics.body(world.bags[0].id).expect("the bag").pos;
    put_diver(&mut world, bag + vec2(-10.0, 0.0));
    assert!(world.in_hose_reach());
    drive(&mut world, "a:60");
    let filled = world.bags[0].air;
    assert!(filled > 10.0, "{filled}");
    assert_eq!(
        world.dive.air, world.tuning.dive.tank,
        "no sub's tank to draw on"
    );

    // Beyond the hose, holding `a` puts no air in it.
    world.tuning.diver.hose = 5.0;
    assert!(!world.in_hose_reach());
    assert!(hud_text(&world).contains(&"NO HOSE HERE   X: VENT".to_string()));
    drive(&mut world, "a:60");
    assert_eq!(world.bags[0].air, filled);
}

#[test]
fn fanning_next_to_a_fragile_relic_clears_it_and_never_scours() {
    let mut world = World::new(1, with_relic("reef", "vase"));
    // Of the silt next to the relic, keep one cell with water over it.
    let keep = (world.silt.iter())
        .position(|silt| {
            let above = Rect::new(silt.cell.x, silt.cell.y - 8.0, silt.cell.w, 8.0);
            world.next_to_relic(silt.cell)
                && !world.map.blocks(above)
                && !world.silt.iter().any(|other| other.cell.overlaps(above))
        })
        .expect("silt next to the relic, open above");
    let cell = world.silt[keep].cell;
    let others: Vec<u32> = (world.silt.iter().enumerate())
        .filter(|&(index, _)| index != keep)
        .map(|(_, silt)| silt.id)
        .collect();
    world.silt.retain(|silt| !others.contains(&silt.id));
    for id in others {
        world.physics.remove(id);
    }
    put_diver(&mut world, vec2(cell.center().x, cell.y - 4.0));
    assert!(hud_text(&world).contains(&"Z: FAN THE SILT BY HAND".to_string()));

    let before = world.diver.air;
    let events = drive(&mut world, "a:240");
    assert!(events.contains(&Event::Cleared), "{events:?}");
    assert!(world.silt.is_empty());
    assert_eq!(world.relic.condition, 100.0);
    // Fanning is hard work: more than the diver's breath alone.
    let depth = world.diver_depth().expect("out");
    let breath = 4.0 * world.tuning.diver.breathe * pressure(depth);
    assert!(before - world.diver.air > breath * 1.2);
}

#[test]
fn the_sub_locks_the_diver_out_and_back_in() {
    let mut world = World::new(1, tuning("dive"));
    assert!(!world.diver_out());
    assert!(world.can_lock_out());
    let before = world.dive.air;
    let cost = world.lockout_cost();
    let events = drive(&mut world, "start wait:1");
    assert_eq!(events, [Event::LockedOut]);
    assert!(world.diver_out() && world.has_sub());
    let spent = before - world.dive.air;
    assert!((spent - cost).abs() < 1.0, "spent {spent} for {cost}");
    // Out, the arrows swim the diver and leave the sub where it is.
    let sub = world.physics.body(world.sub.id).expect("the sub").pos;
    let diver = diver_pos(&world);
    drive(&mut world, "left:30");
    assert!(diver_pos(&world).x < diver.x - 3.0);
    let parked = world.physics.body(world.sub.id).expect("the sub").pos;
    assert!(parked.distance(sub) < 2.0, "{sub:?} {parked:?}");
    assert!(dial(&world, hud::AIR).is_some() && dial(&world, hud::DIVER_AIR).is_some());

    // Back at the hatch, `start` locks it in and fills its tank from the sub's.
    world.diver.air = 200.0;
    drive(&mut world, "right:30 wait:30");
    assert!(world.can_lock_in());
    assert!(hud_text(&world).contains(&"ENTER: LOCK IN".to_string()));
    let before = world.dive.air;
    let events = drive(&mut world, "start wait:1");
    assert_eq!(events, [Event::LockedIn]);
    assert!(!world.diver_out());
    assert_eq!(world.diver.air, world.tuning.diver.tank);
    assert!(before - world.dive.air > world.tuning.diver.tank - 200.0 - 1.0);
    assert!(dial(&world, hud::DIVER_AIR).is_none());
}

#[test]
fn a_lockout_deep_costs_the_sub_more_air_than_one_shallow() {
    let cost = |depth: f32| {
        let mut world = World::new(1, tuning("dive"));
        put_sub(&mut world, vec2(100.0, y_of(depth)));
        let before = world.dive.air;
        let events = drive(&mut world, "start wait:1");
        assert_eq!(events, [Event::LockedOut], "at {depth} m");
        before - world.dive.air
    };
    let (shallow, deep) = (cost(10.0), cost(50.0));
    assert!(deep > 2.5 * shallow, "{shallow} at 10 m, {deep} at 50 m");
}

#[test]
fn the_sub_must_be_still_and_away_from_the_barge_to_lock_out() {
    let mut world = World::new(1, tuning("dive"));
    put_sub(&mut world, vec2(100.0, y_of(20.0)));
    world.physics.set_velocity(world.sub.id, vec2(30.0, 0.0));
    let events = drive(&mut world, "start wait:1");
    assert!(events.is_empty(), "{events:?}");

    let mut world = World::new(1, tuning("dive"));
    put_sub(&mut world, vec2(74.0, y_of(0.5)));
    drive(&mut world, "wait:30");
    assert!(world.docked());
    assert!(!world.can_lock_out());
}

#[test]
fn the_crevice_s_salvage_is_the_diver_s_alone() {
    let world = World::new(1, tuning("dive"));
    let crevice = (world.map.spawns_of("crevice").next())
        .map(|cell| world.map.cell_rect(cell))
        .expect("the room's crevice");
    let piece = (world.salvage.iter())
        .find(|piece| crevice.contains(piece.pos - vec2(0.0, 1.0)))
        .expect("salvage in the crevice")
        .clone();
    let mouth = vec2(crevice.x - 6.0 * 8.0 + 4.0, crevice.center().y);

    // The sub, at its mouth, pushes in as far as it can and never touches it.
    let mut world = World::new(1, tuning("dive"));
    put_sub(&mut world, mouth - vec2(12.0, 0.0));
    let events = drive(&mut world, "right:300");
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::Collected { .. })),
        "{events:?}"
    );
    assert!(world.salvage.contains(&piece));

    // The diver swims in and takes it.
    let mut world = World::new(1, tuning("dive"));
    put_diver(&mut world, mouth);
    let events = drive(&mut world, "right:300");
    assert!(
        events.contains(&Event::Collected {
            kind: piece.kind.clone(),
            value: piece.value
        }),
        "{events:?}"
    );
}

#[test]
fn fanning_stirs_the_silt_round_the_hand_too_less_farther_out() {
    let mut world = World::new(1, with_relic("reef", "vase"));
    // A surface cell of the mound with silt beside it.
    let (index, cell) = (world.silt.iter().enumerate())
        .find(|(_, silt)| {
            let beside = silt.cell.center() + vec2(8.0, 0.0);
            reclaimer::airlift::silt_frame(&world, silt) != 0
                && world.silt.iter().any(|other| other.cell.center() == beside)
        })
        .map(|(index, silt)| (index, silt.cell))
        .expect("a surface cell with silt beside it");
    let beside = cell.center() + vec2(8.0, 0.0);
    put_diver(&mut world, vec2(cell.center().x, cell.y - 4.0));
    assert_eq!(world.work(), Some(Work::Fan(index)));
    drive(&mut world, "a:30");
    let left = |at: Vec2| {
        (world.silt.iter())
            .find(|silt| silt.cell.center() == at)
            .map_or(0.0, |silt| silt.left)
    };
    let (fanned, stirred) = (left(cell.center()), left(beside));
    assert!(fanned < stirred && stirred < 1.0, "{fanned} fanned, {stirred} beside");
    assert_eq!(world.relic.condition, 100.0);
}
