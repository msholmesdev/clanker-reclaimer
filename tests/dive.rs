//! The dive: air that the crew, the motor and the bag spend, a hull that strains
//! beyond its rating, the barge where `start` surfaces, and the payoff.

mod common;

use common::{drive, hud_text, play, put_relic, put_sub, salvage_on_sub, tuning};
use engine::prelude::*;
use reclaimer::{DiveTuning, Ending, Event, Tuning, World};

/// The default tuning with the dive's numbers changed by `change`.
fn with_dive(start: &str, change: impl FnOnce(&mut DiveTuning)) -> Tuning {
    let mut tuning = tuning(start);
    change(&mut tuning.dive);
    tuning
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.05
}

#[test]
fn the_crew_breathes_the_tank_down_and_the_motor_spends_more() {
    let tuning = with_dive("dive", |dive| {
        dive.tank = 1000.0;
        dive.breathe = 6.0;
        dive.motor = 3.0;
    });
    let (resting, _) = play(tuning.clone(), "wait:600");
    assert!(
        close(resting.dive.air, 940.0),
        "{} litres after 10 s at rest",
        resting.dive.air
    );
    let (moving, _) = play(tuning, "right:600");
    assert!(
        close(moving.dive.air, 910.0),
        "{} litres after 10 s of thrust",
        moving.dive.air
    );
}

#[test]
fn filling_the_bag_draws_from_the_tank() {
    let tuning = with_dive("shaft", |dive| {
        dive.breathe = 6.0;
        dive.motor = 3.0;
    });
    let tank = tuning.dive.tank;
    let (world, _) = play(tuning, "a wait:5 a:120");
    let bag = common::bag(&world);
    let breathed = 6.0 * world.tick as f32 * DT;
    let drawn = tank - breathed - world.dive.air;
    assert!(
        bag.air > 100.0,
        "two seconds of air put {} litres in the bag",
        bag.air
    );
    assert!(
        (drawn - bag.air).abs() < 0.5,
        "the tank gave {drawn}, the bag holds {}",
        bag.air
    );
}

#[test]
fn an_empty_tank_cannot_fill_the_bag() {
    let tuning = with_dive("shaft", |dive| dive.tank = 40.0);
    let (world, _) = play(tuning, "a wait:5 a:120");
    assert!(
        world.payoff.is_some(),
        "the dive went on with an empty tank"
    );
    let bag = common::bag(&world);
    assert!(
        bag.air < 40.0,
        "the bag holds {} litres from a tank of 40",
        bag.air
    );
}

#[test]
fn an_empty_tank_ends_the_dive_and_loses_the_hold() {
    let tuning = with_dive("dive", |dive| {
        dive.tank = 60.0;
        dive.breathe = 6.0;
    });
    let mut world = World::new(1, tuning);
    salvage_on_sub(&mut world, 0);
    let events = drive(&mut world, "wait:660");
    assert_eq!(
        world.dive.cargo.len(),
        1,
        "the piece on the sub was not taken"
    );
    let payoff = world.payoff.as_ref().expect("the dive ended");
    assert_eq!(payoff.ending, Ending::OutOfAir);
    assert_eq!(payoff.total, 0, "the hold was sold: {payoff:?}");
    assert_eq!(world.career.bank, 0);
    assert!(payoff.lines.iter().any(|line| !line.kept && line.value > 0));
    let ended = events
        .iter()
        .position(|event| matches!(event, Event::OutOfAir { .. }));
    assert!(ended.is_some(), "{events:?}");
    let frames = payoff.frames;
    assert!(
        (599..=601).contains(&frames),
        "the air ran out on step {frames}, not about 600"
    );
    assert!(hud_text(&world).contains(&"DIVE 1: OUT OF AIR".to_string()));
}

#[test]
fn the_hull_strains_only_beyond_its_rating_and_more_the_deeper() {
    // The sub starts 3.3 m down, and holds its depth with no input.
    let (shallow, _) = play(with_dive("dive", |dive| dive.rating = 10.0), "wait:120");
    assert_eq!(shallow.dive.hull, 100.0);

    let depth = shallow.sub_depth();
    let strained = |over: f32| {
        let tuning = with_dive("dive", |dive| {
            dive.rating = depth - over;
            dive.strain = 2.0;
        });
        let (world, _) = play(tuning, "wait:120");
        100.0 - world.dive.hull
    };
    let (near, far) = (strained(1.0), strained(3.0));
    assert!(close(near, 4.0), "1 m beyond the rating cost {near} in 2 s");
    assert!(close(far, 12.0), "3 m beyond the rating cost {far} in 2 s");
}

#[test]
fn a_hull_strained_to_nothing_ends_the_dive() {
    let tuning = with_dive("dive", |dive| {
        dive.rating = 0.0;
        dive.strain = 100.0;
    });
    let (world, events) = play(tuning, "wait:120");
    let payoff = world.payoff.as_ref().expect("the dive ended");
    assert_eq!(payoff.ending, Ending::HullBreached);
    assert_eq!(world.dive.hull, 0.0);
    assert!(
        events
            .iter()
            .any(|(_, event)| matches!(event, Event::HullBreached { .. }))
    );
    assert!(hud_text(&world).contains(&"DIVE 1: HULL BREACHED".to_string()));
}

#[test]
fn start_surfaces_only_at_the_barge() {
    // The sub starts under the barge, but too deep to dock.
    let (start, _) = play(tuning("dive"), "");
    assert!(!start.docked());
    let (world, _) = play(tuning("dive"), "start wait:5");
    assert!(world.payoff.is_none(), "start ended the dive 3 m down");

    // Away from the barge, at the surface: no.
    let (away, _) = play(tuning("dive"), "right:150 up:60 wait:30 start");
    assert!(!away.docked() && away.payoff.is_none());

    let (docked, _) = play(tuning("dive"), "up:60 wait:30");
    assert!(docked.docked());
    assert!(hud_text(&docked).contains(&"ENTER: SURFACE AND SELL".to_string()));
    let (world, events) = play(tuning("dive"), "up:60 wait:30 start");
    let payoff = world.payoff.as_ref().expect("the dive ended");
    assert_eq!(payoff.ending, Ending::Surfaced);
    let surfaced = (events.iter()).any(|(_, event)| matches!(event, Event::Surfaced { .. }));
    assert!(surfaced, "{events:?}");
}

#[test]
fn surfacing_sells_the_hold() {
    let mut world = World::new(1, tuning("dive"));
    salvage_on_sub(&mut world, 0);
    let value = world.salvage[0].value;
    drive(&mut world, "up:60 wait:30 start");
    let payoff = world.payoff.as_ref().expect("the dive ended");
    assert_eq!(payoff.ending, Ending::Surfaced);
    assert_eq!(payoff.total, value);
    assert_eq!(payoff.bank, value);
    assert_eq!(world.career.bank, value);
    let text = hud_text(&world);
    assert!(text.contains(&"DIVE 1: SURFACED".to_string()), "{text:?}");
    assert!(text.contains(&format!("{value:>5}")), "{text:?}");
}

#[test]
fn a_recovered_relic_is_paid_for_by_its_condition() {
    // The relic brought to the hook a little harmed, hooked, and winched aboard.
    let mut world = World::new(1, tuning("shaft"));
    let hook = world.hook_point().expect("the hook");
    put_relic(&mut world, hook + vec2(10.0, 0.0), 0.0);
    put_sub(&mut world, hook + vec2(-20.0, 0.0));
    world.relic.condition = 70.0;
    drive(&mut world, "a");
    assert!(world.crane.hooked);
    put_sub(&mut world, hook + vec2(-60.0, 40.0));
    drive(&mut world, "wait:3000");
    assert!(
        world.relic.fate.is_some(),
        "the crane has not taken it aboard"
    );
    drive(&mut world, "up:900 wait:60 start");
    let payoff = world.payoff.as_ref().expect("the dive ended");
    assert_eq!(payoff.ending, Ending::Surfaced);
    let relic = &payoff.lines[0];
    let worth = (world.relic_kind().value as f32 * 0.7).round() as u32;
    assert!(relic.kept && relic.name == "TABLET", "{relic:?}");
    assert_eq!(relic.value, worth);
    assert_eq!(payoff.total, worth);
}

#[test]
fn a_relic_left_in_the_water_earns_nothing() {
    let (world, _) = play(tuning("dive"), "up:60 wait:30 start");
    let payoff = world.payoff.as_ref().expect("the dive ended");
    let relic = &payoff.lines[0];
    assert_eq!(
        (relic.name.as_str(), relic.detail.as_str()),
        ("TABLET", "LEFT")
    );
    assert!(!relic.kept);
}

#[test]
fn start_dives_again_with_the_bank_kept() {
    let mut world = World::new(1, tuning("dive"));
    salvage_on_sub(&mut world, 0);
    drive(&mut world, "up:60 wait:30 start wait:5");
    let bank = world.career.bank;
    assert!(bank > 0);
    // The payoff stands until `start`.
    drive(&mut world, "wait:60");
    assert!(world.payoff.is_some());
    drive(&mut world, "start");
    assert!(world.payoff.is_none());
    assert_eq!(world.tick, 0);
    assert_eq!(world.career.bank, bank);
    assert_eq!(world.career.dives, 1);
    assert_eq!(world.dive.air, world.tuning.dive.tank);
    assert!(world.dive.cargo.is_empty());

    // A second dive adds to the bank.
    salvage_on_sub(&mut world, 0);
    let value = world.salvage[0].value;
    drive(&mut world, "wait:5 up:60 wait:30 start");
    assert_eq!(world.career.dives, 2);
    assert_eq!(world.career.bank, bank + value);
    assert!(hud_text(&world).contains(&"DIVE 2: SURFACED".to_string()));
}

#[test]
fn the_hint_warns_of_low_air_and_a_straining_hull() {
    let low = with_dive("dive", |dive| dive.low_air = 1.0);
    let (world, _) = play(low, "wait:5");
    assert!(world.air_low());
    assert!(hud_text(&world).contains(&"AIR LOW: BACK TO THE BARGE".to_string()));

    let deep = with_dive("dive", |dive| dive.rating = 2.0);
    let (world, _) = play(deep, "wait:5");
    assert!(world.straining());
    assert!(hud_text(&world).contains(&"TOO DEEP: THE HULL STRAINS".to_string()));
}
