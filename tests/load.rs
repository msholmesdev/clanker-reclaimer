//! The load: bags rigged to the relic's attach points, the ropes, how an uneven
//! pull tilts it, knocks, and a bag that breaks the surface.

mod common;

use common::{
    bag, dial, drawn, drive, hud_text, play, put_sub, relic, rig_all, tuning, with_relic, work_bag,
};
use engine::prelude::*;
use reclaimer::colors::{BAG, FOAM, HULL_LIGHT};
use reclaimer::relic::tilt;
use reclaimer::view::{BAG_FILLS, bag_frame, bag_quiver};
use reclaimer::{Event, Fate, PX_PER_M, Work, World, depth_of, hud};

/// A world at the shaft with a bag on each of the tablet's points.
fn rigged() -> World {
    let mut world = World::new(1, tuning("shaft"));
    rig_all(&mut world);
    world
}

/// Fills each bag in turn, `steps` at a time, `rounds` times.
fn fill_evenly(world: &mut World, steps: u32, rounds: u32) {
    for _ in 0..rounds {
        for index in 0..world.bags.len() {
            work_bag(world, index, "a", steps);
        }
    }
}

#[test]
fn a_relic_at_rest_on_the_seabed_stays_whole_and_still() {
    for kind in ["tablet", "column", "vase"] {
        for start in ["dive", "shaft"] {
            let tuning = with_relic(start, kind);
            let (begin, _) = play(tuning.clone(), "");
            let (world, events) = play(tuning, "wait:600");
            assert_eq!(events, [], "{kind} at {start}");
            assert_eq!(world.relic.condition, 100.0, "{kind} at {start}");
            let moved = relic(&world).0.distance(relic(&begin).0);
            assert!(moved < 0.5, "the {kind} moved {moved} pixels at {start}");
            let angle = world.physics.body(world.relic.id).expect("a body").angle;
            assert!(angle.abs() < 0.01, "the {kind} turned {angle} at {start}");
        }
    }
}

#[test]
fn the_sub_rigs_a_bag_only_from_near_an_attach_point() {
    let (far, events) = play(tuning("shaft"), "up:120 right:30 a wait:10 a:30");
    assert_eq!(events, []);
    assert!(far.bags.is_empty());

    // The shaft's sub is beside the tablet's left point.
    let (near, events) = play(tuning("shaft"), "a wait:10");
    assert_eq!(events, [(1, Event::Rigged { point: 0 })]);
    let bag = bag(&near);
    let body = near.physics.body(bag.id).expect("the bag's body");
    let point = near.attach_point(0).expect("the point");
    assert!(
        (body.pos.x - point.x).abs() < 1.0,
        "the bag is over its point"
    );
    assert!(body.pos.y < point.y);
    assert_eq!(bag.air, 0.0);
}

#[test]
fn the_sub_carries_only_so_many_bags_and_rigs_one_a_point() {
    let world = rigged();
    assert_eq!(world.bags.len(), 2);
    assert_ne!(world.bags[0].point, world.bags[1].point);
    assert!((0..2).all(|point| world.rig_point(point).is_none()));

    let mut one = tuning("shaft");
    one.bag.count = 1;
    let mut world = World::new(1, one);
    drive(&mut world, "a wait:1");
    assert_eq!(world.bags.len(), 1);
    assert!(
        world.rig_point(1).is_none(),
        "a second bag from a sub that carries one"
    );
    assert!(!matches!(world.work(), Some(Work::Rig(_))));
}

#[test]
fn one_bag_on_one_end_tilts_the_relic() {
    let mut world = World::new(1, tuning("shaft"));
    drive(&mut world, "a wait:1");
    work_bag(&mut world, 0, "a", 360);
    drive(&mut world, "wait:120");
    let angle = world.physics.body(world.relic.id).expect("a body").angle;
    // The left point rises: a turn clockwise on screen.
    assert!(
        angle > 0.4,
        "one bag on the left end turned the tablet {angle}"
    );
    let left = world.attach_point(0).expect("a point");
    let right = world.attach_point(1).expect("a point");
    assert!(left.y < right.y - 4.0, "{left:?} is not above {right:?}");
}

#[test]
fn two_bags_filled_evenly_lift_it_level() {
    let mut world = rigged();
    let start = relic(&world).0;
    fill_evenly(&mut world, 30, 10);
    put_sub(&mut world, start + vec2(-40.0, -40.0));
    let mut most: f32 = 0.0;
    for _ in 0..240 {
        drive(&mut world, "wait:1");
        let body = world.physics.body(world.relic.id).expect("a body");
        most = most.max(tilt(body.angle));
    }
    let risen = start.y - relic(&world).0.y;
    assert!(risen > 6.0, "the relic rose {risen} pixels");
    assert!(most < 0.15, "two even bags let it tilt {most} radians");
}

#[test]
fn the_ropes_keep_the_bags_at_their_length() {
    let mut world = rigged();
    fill_evenly(&mut world, 40, 6);
    drive(&mut world, "wait:300");
    let rope = world.tuning.bag.rope * PX_PER_M;
    for bag in &world.bags {
        let length = world.rope_length(bag).expect("a rope");
        assert!(
            (length - rope).abs() < 1.5,
            "the rope of {rope} pixels is {length} long"
        );
    }
}

#[test]
fn the_sub_works_the_nearest_bag_and_only_from_near_it() {
    let mut world = rigged();
    work_bag(&mut world, 1, "a", 60);
    assert_eq!(world.bags[0].air, 0.0, "the far bag took air");
    assert!(world.bags[1].air > 0.0);
    assert_eq!(world.worked_bag().map(|bag| bag.id), Some(world.bags[1].id));

    // Far away, `a` does nothing to either.
    let air = world.bags[1].air;
    let away = relic(&world).0 + vec2(-60.0, -120.0);
    put_sub(&mut world, away);
    drive(&mut world, "a:60");
    assert_eq!(world.bags[1].air, air);
    assert!(hud_text(&world).contains(&"TOO FAR FROM THE BAGS".to_string()));
}

#[test]
fn venting_lets_air_out() {
    let mut world = rigged();
    work_bag(&mut world, 0, "a", 120);
    let filled = world.bags[0].air;
    work_bag(&mut world, 0, "b", 30);
    assert!(world.bags[0].air < filled && world.bags[0].venting);
    work_bag(&mut world, 0, "b", 600);
    assert_eq!(world.bags[0].air, 0.0);
}

#[test]
fn too_little_air_leaves_the_relic_on_the_seabed() {
    let mut world = rigged();
    let start = relic(&world).0;
    fill_evenly(&mut world, 60, 1);
    drive(&mut world, "wait:300");
    assert!(world.lift() < world.relic_kind().wet_weight);
    assert!(relic(&world).0.distance(start) < 1.0);
}

#[test]
fn a_dropped_relic_is_knocked_by_the_seabed() {
    let (world, events) = play(tuning("drop"), "wait:600");
    let knocks: Vec<&Event> = (events.iter().map(|(_, event)| event))
        .filter(|event| matches!(event, Event::Knocked { .. }))
        .collect();
    assert_eq!(knocks.len(), 1, "one fall is one knock: {events:?}");
    let Event::Knocked { speed, loss } = knocks[0] else {
        unreachable!()
    };
    let fragile_above = world.relic_kind().fragile_above;
    assert!(*speed > fragile_above);
    assert_eq!(
        *loss,
        (speed - fragile_above) * world.tuning.relic.loss_per_mps
    );
    assert_eq!(world.relic.condition, 100.0 - loss);
}

#[test]
fn a_gentle_touch_costs_nothing() {
    // The sub drifts up to the relic, then pushes it along in short bursts.
    let script = format!("right:14 wait:40 {}", "right:4 wait:4 ".repeat(60));
    let (start, _) = play(tuning("shaft"), "");
    let (world, events) = play(tuning("shaft"), &script);
    let pushed = relic(&world).0.x - relic(&start).0.x;
    assert!(pushed > 4.0, "the sub pushed the relic {pushed} pixels");
    assert_eq!(events, []);
    assert_eq!(world.relic.condition, 100.0);
}

#[test]
fn an_unvented_lift_runs_away_and_its_bags_broach_at_the_surface() {
    let mut world = rigged();
    fill_evenly(&mut world, 30, 10);
    let away = relic(&world).0 + vec2(-40.0, -40.0);
    put_sub(&mut world, away);

    // It gathers speed all the way: faster in the shallows than when it left.
    drive(&mut world, "wait:300");
    let (slow, low_lift) = (world.readout().ascent_rate, world.lift());
    drive(&mut world, "wait:600");
    let fast = world.readout().ascent_rate;
    assert!(
        slow > 0.0 && fast > slow + 0.3,
        "{slow} m/s low, {fast} m/s higher"
    );
    assert!(world.lift() > low_lift + 20.0);

    // At the surface the bags tip and lose their air; the crane takes nothing
    // it has not hooked, so the relic sinks again, and the seabed knocks it.
    let events = drive(&mut world, "wait:4000");
    assert!(events.contains(&Event::Broached), "{events:?}");
    assert!(world.relic.fate.is_none(), "{:?}", world.relic.fate);
    assert!(world.bags.iter().all(|bag| bag.air == 0.0));
    let depth = depth_of(relic(&world).0.y);
    assert!(depth > 50.0, "the relic is {depth} m down");
    assert!(world.relic.condition < 100.0);
}

#[test]
fn a_relic_knocked_to_nothing_is_destroyed_with_its_bags() {
    let mut tuning = tuning("drop");
    tuning.relic.loss_per_mps = 500.0;
    let (world, events) = play(tuning, "wait:600");
    assert_eq!(world.relic.condition, 0.0);
    assert!(matches!(world.relic.fate, Some(Fate::Destroyed { .. })));
    assert!(
        world.physics.body(world.relic.id).is_none(),
        "the broken relic is still a body"
    );
    assert!(
        events
            .iter()
            .any(|(_, event)| matches!(event, Event::Destroyed { .. }))
    );
    assert!(hud_text(&world).contains(&"RELIC BROKEN".to_string()));

    // Rigged, its bags go with it.
    let mut world = rigged();
    world.relic.condition = 0.0;
    drive(&mut world, "wait:1");
    assert!(world.bags.is_empty());
    assert_eq!(
        world
            .physics
            .bodies()
            .filter(|body| body.kind == physics::prelude::BodyKind::Dynamic)
            .count(),
        1
    );
}

#[test]
fn the_lift_gauge_reads_the_bags_against_the_weight_and_the_rate_the_rise() {
    let mut world = rigged();
    let mark = (hud::GAUGE / hud::OVER).round();
    let needle = |world: &World| {
        let (rate, color) = dial(world, hud::RATE).expect("the rate gauge");
        let (whole, _) = dial(world, hud::CONDITION).expect("the condition");
        (whole.y - rate.y, color)
    };
    let (still, _) = needle(&world);

    // Some air, not enough: the bags' color, under the mark at the weight.
    fill_evenly(&mut world, 60, 1);
    let readout = world.readout();
    assert!(readout.lift < readout.weight);
    let (lift, color) = dial(&world, hud::LIFT).expect("the lift gauge");
    assert_eq!(color, BAG);
    assert!(lift.h > 0.0 && lift.h < mark, "{} of {mark}", lift.h);
    assert_eq!(needle(&world), (still, FOAM));

    // Enough: caution, at the mark or over it, and the needle up from the middle.
    for _ in 0..40 {
        if world.readout().lift >= world.readout().weight {
            break;
        }
        fill_evenly(&mut world, 30, 1);
    }
    let (lift, color) = dial(&world, hud::LIFT).expect("the lift gauge");
    assert_eq!(color, HULL_LIGHT);
    assert!(lift.h >= mark, "{} of {mark}", lift.h);
    // A little more, so it is well under way.
    fill_evenly(&mut world, 60, 1);
    drive(&mut world, "wait:120");
    let rate = world.readout().ascent_rate;
    assert!(rate > 0.1, "it rises at {rate} m/s");
    assert!(needle(&world).0 > still, "the needle did not rise");
}

#[test]
fn a_bag_is_drawn_fuller_as_it_rises_and_limp_once_it_broaches() {
    let mut world = World::new(1, with_relic("shaft", "vase"));
    drive(&mut world, "a wait:5");
    assert_eq!(
        bag_frame(&world, bag(&world)),
        0,
        "an empty bag is a sleeve"
    );
    assert_eq!(drawn(&world, "bag"), 1);

    // Filling, it quivers, and the air shows on its way down the hose.
    work_bag(&mut world, 0, "a", 200);
    assert!(bag(&world).filling);
    assert_eq!(drawn(&world, "puff"), 2);
    let quivers: Vec<i32> = (0..24).map(|tick| bag_quiver(bag(&world), tick)).collect();
    assert!(quivers.contains(&1) && quivers.contains(&0), "{quivers:?}");
    let (air, filled) = (bag(&world).air, bag_frame(&world, bag(&world)));
    assert!(0 < filled && filled < BAG_FILLS, "frame {filled}");

    // Let go, the same air is more litres the higher it is: the bag swells.
    let mut fullest = filled;
    let mut events = Vec::new();
    for _ in 0..3000 {
        events.extend(drive(&mut world, "wait:1"));
        if events.contains(&Event::Broached) {
            break;
        }
        let bag = bag(&world);
        assert!(!bag.filling && bag.air <= air);
        fullest = fullest.max(bag_frame(&world, bag));
    }
    assert!(fullest > filled, "it rose from frame {filled} to {fullest}");
    assert!(events.contains(&Event::Broached), "{events:?}");
    assert_eq!(bag_frame(&world, bag(&world)), 0, "a broached bag is limp");
}
