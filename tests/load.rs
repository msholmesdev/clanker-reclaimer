//! The load: rigging, the rope, knocks, the crane, and the checks M1 ends on
//! that a script can make.

mod common;

use common::{hud_text, play, tuning};
use engine::prelude::*;
use reclaimer::{Event, Outcome, PX_PER_M, Tuning, World, depth_of};

fn relic(world: &World) -> (Vec2, Vec2) {
    let body = world.physics.body(world.relic.id).expect("the relic's body");
    (body.pos, body.vel)
}

#[test]
fn a_relic_at_rest_on_the_seabed_stays_whole_and_still() {
    let (start, _) = play(Tuning::default(), "");
    let (world, events) = play(Tuning::default(), "wait:600");
    assert_eq!(events, []);
    assert_eq!(world.relic.condition, 100.0);
    let moved = relic(&world).0.distance(relic(&start).0);
    assert!(moved < 0.5, "the relic moved {moved} pixels in ten seconds");
}

#[test]
fn the_sub_rigs_the_bag_only_from_near_the_relic() {
    let (far, events) = play(Tuning::default(), "a wait:10 a:30");
    assert_eq!(events, []);
    assert!(far.bag.is_none());

    let (near, events) = play(tuning("shaft"), "a wait:10");
    assert_eq!(events, [(1, Event::Rigged)]);
    let bag = near.bag.as_ref().expect("a bag");
    let body = near.physics.body(bag.id).expect("the bag's body");
    assert!(body.pos.y < relic(&near).0.y, "the bag is above the relic");
    assert_eq!(bag.air, 0.0);
}

#[test]
fn the_rope_keeps_the_bag_at_its_length_from_the_relic() {
    let (world, _) = play(tuning("shaft"), "a wait:5 a:600 wait:900");
    let rope = world.tuning.bag.rope * PX_PER_M;
    let length = world.rope_length().expect("a rope");
    let depth = depth_of(relic(&world).0.y);
    assert!(depth < 55.0, "the relic is still {depth} m deep");
    assert!((length - rope).abs() < 1.0, "the rope of {rope} pixels is {length} long");
}

#[test]
fn the_sub_works_the_bag_only_from_near_it() {
    // Rig, fly well away, then hold `a`: no air goes in.
    let (world, _) = play(tuning("shaft"), "a wait:5 up:240 a:120");
    assert!(!world.in_reach());
    assert_eq!(world.bag.as_ref().expect("a bag").air, 0.0);
    assert!(hud_text(&world).contains(&"TOO FAR FROM THE BAG".to_string()));
}

#[test]
fn too_little_air_leaves_the_relic_on_the_seabed() {
    let (start, _) = play(tuning("shaft"), "");
    // Four seconds of air is about 60 kg against 120.
    let (world, events) = play(tuning("shaft"), "a wait:5 a:240 wait:300");
    assert!(world.lift() < world.tuning.relic.wet_weight);
    assert!(relic(&world).0.distance(relic(&start).0) < 0.5);
    assert_eq!(events, [(1, Event::Rigged)]);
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
    let tuning = &world.tuning.relic;
    assert!(*speed > tuning.fragile_above);
    assert_eq!(*loss, (speed - tuning.fragile_above) * tuning.loss_per_mps);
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
fn an_unvented_lift_from_the_bottom_runs_away_and_harms_the_relic() {
    // Ten seconds of air, enough to leave the seabed, and then hands off.
    let script = "a wait:5 a:600 wait:3000";
    let tuning = tuning("shaft");
    let safe_rate = tuning.crane.safe_rate;

    // It gathers speed all the way: faster in the shallows than when it left.
    let (low, _) = play(tuning.clone(), "a wait:5 a:600 wait:300");
    let (high, _) = play(tuning.clone(), "a wait:5 a:600 wait:1500");
    let (slow, fast) = (low.readout().ascent_rate, high.readout().ascent_rate);
    assert!(slow > 0.0 && fast > slow + 0.3, "{slow} m/s low, {fast} m/s higher");
    assert!(high.lift() > low.lift() + 20.0);

    let (world, events) = play(tuning, script);
    let Some(Outcome::Recovered { condition, .. }) = world.outcome else {
        panic!("the lift did not reach the crane: {:?}", world.outcome);
    };
    assert!(condition < 100.0, "a runaway lift left the relic whole");
    let arrival = (events.iter()).find_map(|(_, event)| match event {
        Event::Knocked { speed, .. } => Some(*speed),
        _ => None,
    });
    assert!(arrival.is_some_and(|speed| speed > safe_rate), "{events:?}");
}

#[test]
fn the_crane_takes_the_relic_and_its_bag_out_of_the_water() {
    let (world, events) = play(tuning("shaft"), "a wait:5 a:600 wait:3000");
    assert!(world.physics.body(world.relic.id).is_none());
    assert!(world.bag.is_none());
    assert_eq!(world.physics.bodies().count(), 1, "only the sub is left");
    let recovered = (events.iter()).filter(|(_, event)| matches!(event, Event::Recovered { .. }));
    assert_eq!(recovered.count(), 1);
    let text = hud_text(&world);
    assert!(text.contains(&"RELIC RECOVERED".to_string()), "{text:?}");
    assert!(text.iter().any(|line| line.starts_with("CONDITION")), "{text:?}");
}

#[test]
fn start_dives_again_once_the_lift_has_ended() {
    let (fresh, _) = play(tuning("shaft"), "");
    let (ended, _) = play(tuning("shaft"), "a wait:5 a:600 wait:3000");
    assert!(ended.outcome.is_some());
    let (again, _) = play(tuning("shaft"), "a wait:5 a:600 wait:3000 start");
    assert_eq!(again.outcome, None);
    assert_eq!(again.tick, 0);
    assert_eq!(again.physics, fresh.physics);

    // Before the end, `start` does nothing.
    let (during, _) = play(tuning("shaft"), "a wait:5 start wait:5");
    assert!(during.bag.is_some());
}

#[test]
fn a_relic_knocked_to_nothing_is_destroyed() {
    let tuning = Tuning {
        relic: reclaimer::RelicTuning {
            loss_per_mps: 500.0,
            ..Tuning::default().relic
        },
        ..tuning("drop")
    };
    let (world, events) = play(tuning, "wait:600");
    assert_eq!(world.relic.condition, 0.0);
    assert!(matches!(world.outcome, Some(Outcome::Destroyed { .. })));
    assert!(events.iter().any(|(_, event)| matches!(event, Event::Destroyed { .. })));
    assert!(hud_text(&world).contains(&"RELIC DESTROYED".to_string()));
}
