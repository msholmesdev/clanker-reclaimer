//! The crane: its hook hangs only so deep, the bags bring the relic to it, and
//! hooked, the crane takes the bags' place and winches the relic aboard.

mod common;

use common::{drive, hud_text, put_relic, put_sub, relic, rig_all, tuning};
use engine::prelude::*;
use reclaimer::dive::y_of;
use reclaimer::{Event, Fate, PX_PER_M, Work, World, depth_of};

/// A world with the relic `offset` from the hook and the sub beside the hook.
fn at_the_hook(offset: Vec2) -> World {
    let mut world = World::new(1, tuning("shaft"));
    let hook = world.hook_point().expect("the hook");
    put_relic(&mut world, hook + offset, 0.0);
    put_sub(&mut world, hook + vec2(-20.0, 0.0));
    world
}

#[test]
fn the_hook_hangs_at_the_cable_s_depth() {
    let world = World::new(1, tuning("dive"));
    let hook = world.hook_point().expect("the hook");
    assert_eq!(hook.y, y_of(world.tuning.crane.cable));
    assert!(!world.hook_in_reach());
    assert!(!world.crane.hooked);
}

#[test]
fn a_relic_out_of_the_hook_s_reach_is_not_hooked() {
    let mut world = at_the_hook(vec2(60.0, 10.0));
    assert_eq!(world.work(), Some(Work::Hook));
    assert!(!world.hook_in_reach());
    assert!(hud_text(&world).contains(&"BRING THE RELIC TO THE HOOK".to_string()));
    let events = drive(&mut world, "a");
    assert!(!world.crane.hooked && events.is_empty(), "{events:?}");
}

#[test]
fn hooked_the_crane_takes_the_bags_place_and_winches_the_relic_aboard() {
    let mut world = at_the_hook(vec2(10.0, 0.0));
    rig_all(&mut world);
    let hook = world.hook_point().expect("the hook");
    put_sub(&mut world, hook + vec2(-20.0, 0.0));
    assert!(world.hook_in_reach());
    assert!(hud_text(&world).contains(&"Z: HOOK THE CRANE".to_string()));

    let bags: Vec<u32> = world.bags.iter().map(|bag| bag.id).collect();
    let events = drive(&mut world, "a");
    assert_eq!(events, [Event::Hooked]);
    assert!(world.crane.hooked && world.bags.is_empty());
    assert!(
        bags.iter().all(|&id| world.physics.body(id).is_none()),
        "the bags are in the water"
    );
    assert!(hud_text(&world).contains(&"ON THE HOOK".to_string()));

    // Out of the sub's way, it rises at the winch's rate.
    put_sub(&mut world, hook + vec2(-60.0, 40.0));
    drive(&mut world, "wait:600");
    let rate = -relic(&world).1.y / PX_PER_M;
    assert!(
        (rate - world.tuning.crane.winch).abs() < 0.1,
        "it rises at {rate} m/s"
    );

    let events = drive(&mut world, "wait:2400");
    let Some(Fate::Recovered { condition, .. }) = world.relic.fate else {
        panic!(
            "not aboard: {:?} at {} m",
            world.relic.fate,
            depth_of(hook.y)
        );
    };
    assert_eq!(condition, 100.0, "{events:?}");
    assert!(world.physics.body(world.relic.id).is_none() && !world.crane.hooked);
    let text = hud_text(&world);
    assert!(
        text.iter().any(|line| line.starts_with("RELIC ABOARD")),
        "{text:?}"
    );
    // The dive goes on: the sub still has to surface.
    assert!(world.payoff.is_none());
}
