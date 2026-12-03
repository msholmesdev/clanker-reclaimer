//! The game as a whole: its assets folder is its asset list, its first frame
//! shows the room and the dials and readouts, and a run is the same every time.

mod common;

use std::path::Path;

use common::{dial, drawn, drive, hud_text, play, tuning};
use engine::assets::check_folder;
use engine::prelude::*;
use reclaimer::colors::{BAG, FOAM, STONE_LIGHT};
use reclaimer::{Event, PX_PER_M, World, depth_of, hud, scenarios};

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

#[test]
fn the_room_is_sixty_meters_deep_with_the_relic_on_the_seabed() {
    let world = World::new(1, tuning("dive"));
    let relic = world
        .physics
        .body(world.relic.id)
        .expect("the relic's body");
    let depth = depth_of(relic.pos.y);
    assert!(
        (58.0..=60.0).contains(&depth),
        "the relic is {depth} m deep"
    );
    let room_h = (world.map.height() * world.map.cell_size().1) as f32;
    let floor = world.map.cell_at(vec2(relic.pos.x, relic.pos.y + 10.0));
    assert!(floor.is_some_and(|cell| world.map.is_solid(cell)));
    assert!(depth_of(room_h) > 60.0);
}

#[test]
fn an_overhang_lies_between_the_relic_and_the_surface() {
    let world = World::new(1, tuning("dive"));
    let relic = world
        .physics
        .body(world.relic.id)
        .expect("the relic's body");
    let mut rock_above = false;
    let mut y = relic.pos.y - 10.0;
    while depth_of(y) > 0.0 {
        let cell = world
            .map
            .cell_at(vec2(relic.pos.x, y))
            .expect("a cell of the room");
        rock_above |= world.map.is_solid(cell);
        y -= 4.0;
    }
    assert!(
        rock_above,
        "nothing is above the relic at x {}",
        relic.pos.x
    );
}

#[test]
fn the_first_frame_draws_the_room_the_sub_and_the_relic() {
    let world = World::new(1, tuning("dive"));
    let mut list = DrawList::new();
    world.draw(&mut list);
    for kind in ["room", "sub", "relic", "hud"] {
        assert!(
            list.tagged(kind).count() >= 1,
            "nothing tagged `{kind}` is drawn"
        );
    }
    assert_eq!(
        list.tagged("bag").count(),
        0,
        "a bag is drawn before it is rigged"
    );
}

#[test]
fn the_hud_reads_the_dials_and_the_load() {
    // Under the barge, full of air and whole: both bars their whole length,
    // the depth, an empty hold, and no suction with the airlift off.
    let world = World::new(1, tuning("dive"));
    let text = hud_text(&world);
    assert!(text.contains(&"3.3m".to_string()), "{text:?}");
    for id in [hud::AIR, hud::HULL_LEFT] {
        let (rect, color) = dial(&world, id).expect("a bar");
        assert_eq!((rect.w, color), (hud::BAR, FOAM), "bar {id}");
    }
    assert_eq!((drawn(&world, "held"), drawn(&world, "slot")), (0, 3));
    assert!(dial(&world, hud::SUCTION).is_none());
    // The relic is far under the screen: its depth by an arrow, and no gauges.
    assert!(text.contains(&"59m".to_string()), "{text:?}");
    assert!(dial(&world, hud::LIFT).is_none());

    // Beside the relic, its gauges: no lift, still, and whole.
    let world = World::new(1, tuning("shaft"));
    let (lift, lift_color) = dial(&world, hud::LIFT).expect("the lift gauge");
    assert_eq!((lift.h, lift_color), (0.0, BAG));
    let (rate, rate_color) = dial(&world, hud::RATE).expect("the rate gauge");
    let (whole, whole_color) = dial(&world, hud::CONDITION).expect("the condition");
    assert_eq!(rate_color, FOAM);
    assert_eq!(
        whole.y - rate.y,
        (hud::GAUGE + 1.0) / 2.0 + 2.0,
        "the needle of a still relic is not at the gauge's middle"
    );
    assert_eq!((whole.w, whole_color), (hud::STRIP, STONE_LIGHT));
    assert!(
        dial(&world, hud::LEVEL).is_none(),
        "a tablet, which bears any tilt, has a level"
    );

    // A column, which has to be kept level, has one, its bubble in the middle.
    let column = World::new(1, common::with_relic("shaft", "column"));
    let (bubble, color) = dial(&column, hud::LEVEL).expect("a column's level");
    let (whole, _) = dial(&column, hud::CONDITION).expect("the condition");
    assert_eq!(color, FOAM);
    assert_eq!(bubble.x + bubble.w / 2.0, whole.x + whole.w / 2.0);
}

#[test]
fn the_readout_follows_the_bodies() {
    let (world, _) = play(tuning("shaft"), "a wait:5 a:300");
    let readout = world.readout();
    let relic = world
        .physics
        .body(world.relic.id)
        .expect("the relic's body");
    assert_eq!(readout.load_depth, Some(depth_of(relic.pos.y)));
    assert_eq!(readout.ascent_rate, -relic.vel.y / PX_PER_M);
    assert_eq!(readout.lift, world.lift());
    assert!(
        readout.lift > 60.0,
        "five seconds of air lift {}",
        readout.lift
    );
}

#[test]
fn every_start_makes_a_world_that_holds_its_rules() {
    for start in scenarios::NAMES {
        let script = Script::parse_inline("wait:120").expect("a valid inline script");
        let run = Run::<World>::new(1, tuning(start), script);
        if let Err(failure) = check_per_step(&run) {
            panic!("start `{start}`: {failure:?}");
        }
    }
}

#[test]
fn a_lift_is_the_same_every_time_and_after_a_restore() {
    let script = Script::parse_inline("a wait:5 a:500 wait:200 b:30 left:40 wait:60")
        .expect("a valid inline script");
    let run = Run::<World>::new(1, tuning("shaft"), script);
    if let Err(divergence) = check_determinism(&run) {
        panic!("two runs differ: {divergence:?}");
    }
    if let Err(failure) = check_restore(&run) {
        panic!("a restored run differs: {failure:?}");
    }
}

#[test]
fn the_controls_are_up_at_the_first_dive_and_any_key_closes_them() {
    let mut world = World::new(1, tuning("dive"));
    assert!(world.help);
    let text = hud_text(&world);
    assert!(text.contains(&"CONTROLS".to_string()));
    assert!(text.contains(&" LOCK THE DIVER OUT".to_string()));
    // An arrow closes the panel and flies the sub as well.
    let before = world.physics.body(world.sub.id).expect("the sub").pos;
    drive(&mut world, "down:10");
    assert!(!world.help);
    assert!(!hud_text(&world).contains(&"CONTROLS".to_string()));
    let after = world.physics.body(world.sub.id).expect("the sub").pos;
    assert!(after.y > before.y, "the sub went from {before:?} to {after:?}");
}

#[test]
fn enter_closes_the_controls_and_still_locks_the_diver_out() {
    let mut world = World::new(1, tuning("dive"));
    assert!(world.help && world.can_lock_out());
    assert!(hud_text(&world).contains(&"ENTER: LOCK OUT THE DIVER".to_string()));
    let events = drive(&mut world, "start wait:1");
    assert_eq!(events, [Event::LockedOut]);
    assert!(!world.help);
}

#[test]
fn enter_where_it_does_nothing_else_brings_the_controls_back() {
    let mut world = World::new(1, tuning("dive"));
    // Moving, the sub cannot lock out, so `start` has nothing else to do.
    drive(&mut world, "down:30");
    assert!(!world.help && !world.can_lock_out() && !world.docked());
    assert!(hud_text(&world).contains(&"ENTER: CONTROLS".to_string()));
    let events = drive(&mut world, "down+start");
    assert!(events.is_empty(), "{events:?}");
    assert!(world.help && !world.diver_out());
    drive(&mut world, "wait:1 start");
    assert!(!world.help);
}

#[test]
fn the_reef_shows_the_diver_its_own_controls() {
    let world = World::new(1, tuning("reef"));
    assert!(world.help);
    let text = hud_text(&world);
    assert!(text.contains(&"SWIM THE DIVER".to_string()));
    assert!(text.contains(&" CLIMB ABOARD, SELL".to_string()));
}

#[test]
fn the_controls_come_up_on_their_own_only_at_the_first_dive() {
    let mut world = World::new(1, tuning("dive"));
    drive(&mut world, "down:5 wait:60 up:40 wait:60 start");
    assert!(world.payoff.is_some(), "the dive did not end at the barge");
    drive(&mut world, "wait:1 start");
    assert!(world.payoff.is_none() && world.career.dives == 1);
    assert!(!world.help);
}
