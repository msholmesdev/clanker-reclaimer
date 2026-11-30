//! The pressure model of `docs/design.md`, as numbers and as the bag in the water
//! follows it.

mod common;

use common::{play, tuning};
use engine::prelude::Game;
use reclaimer::lift::{capacity, pressure, volume};
use reclaimer::{Tuning, depth_of};

#[test]
fn pressure_is_one_atmosphere_and_one_more_every_ten_meters() {
    assert_eq!(pressure(0.0), 1.0);
    assert_eq!(pressure(10.0), 2.0);
    assert_eq!(pressure(60.0), 7.0);
    assert_eq!(pressure(-3.0), 1.0, "above the surface it is one");
}

#[test]
fn a_bag_holds_its_air_divided_by_the_pressure() {
    assert_eq!(volume(840.0, 7.0, 200.0), 120.0);
    assert_eq!(volume(840.0, 6.0, 200.0), 140.0);
}

#[test]
fn a_bag_is_never_larger_than_its_size() {
    assert_eq!(volume(840.0, 1.0, 200.0), 200.0);
    assert_eq!(capacity(1.0, 200.0), 200.0);
    assert_eq!(capacity(7.0, 200.0), 1400.0);
}

#[test]
fn the_same_air_lifts_more_as_the_bag_rises() {
    let deep = volume(840.0, pressure(60.0), 200.0);
    let shallow = volume(840.0, pressure(30.0), 200.0);
    assert!(shallow > deep, "{shallow} litres at 30 m, {deep} at 60 m");
}

/// The bag's volume from its air and its depth, as the state has them.
fn modeled(world: &reclaimer::World) -> f32 {
    let bag = common::bag(world);
    let body = world.physics.body(bag.id).expect("the bag's body");
    volume(
        bag.air,
        pressure(depth_of(body.pos.y)),
        world.tuning.bag.v_max,
    )
}

#[test]
fn the_bag_in_the_water_follows_the_model_on_its_way_up() {
    // Two bags with enough air to leave the seabed, then hands off.
    let mut low = reclaimer::World::new(1, tuning("shaft"));
    common::rig_all(&mut low);
    for _ in 0..10 {
        common::work_bag(&mut low, 0, "a", 30);
        common::work_bag(&mut low, 1, "a", 30);
    }
    let away = common::relic(&low).0 + engine::prelude::vec2(-40.0, -40.0);
    common::put_sub(&mut low, away);
    let mut high = low.clone();
    common::drive(&mut high, "wait:900");
    for world in [&low, &high] {
        assert_eq!(world.bag_volume(common::bag(world)), modeled(world));
    }
    let air = |world: &reclaimer::World| common::bag(world).air;
    assert_eq!(air(&low), air(&high), "no air was added or let out");
    let volume = |world: &reclaimer::World| world.bag_volume(common::bag(world));
    assert!(
        volume(&high) > volume(&low) + 10.0,
        "the bag held {} litres low and {} higher up",
        volume(&low),
        volume(&high)
    );
}

#[test]
fn air_beyond_the_bag_s_size_spills() {
    // Far more air than the bag holds at the seabed.
    let tuning = Tuning {
        bag: reclaimer::BagTuning {
            fill_rate: 400.0,
            ..tuning("dive").bag
        },
        ..tuning("shaft")
    };
    let (world, _) = play(tuning, "a wait:5 a:60");
    let bag = common::bag(&world);
    // A second at 400 litres a second under 7 atmospheres is 2800 surface
    // litres; the bag never held more than it does on the seabed.
    let most = capacity(pressure(60.0), world.tuning.bag.v_max);
    assert!(
        bag.air <= most,
        "the bag holds {} of at most {most}",
        bag.air
    );
    assert!(bag.spilling);
    assert_eq!(
        world.bag_volume(common::bag(&world)),
        world.tuning.bag.v_max
    );
}

#[test]
fn venting_lets_air_out_and_filling_puts_it_in() {
    let (filled, _) = play(tuning("shaft"), "a wait:5 a:120");
    let (vented, _) = play(tuning("shaft"), "a wait:5 a:120 b:60");
    let air = |world: &reclaimer::World| common::bag(world).air;
    assert!(air(&filled) > 0.0);
    assert!(air(&vented) < air(&filled));
    let (emptied, _) = play(tuning("shaft"), "a wait:5 a:120 b:600");
    assert_eq!(air(&emptied), 0.0);
}
