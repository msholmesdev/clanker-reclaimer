//! The sub: momentum and drag, a top speed, and the surface it stays under.

mod common;

use common::{play, tuning};
use engine::prelude::*;
use reclaimer::{PX_PER_M, SURFACE_Y, World, sub::SUB_RADIUS};

fn sub(world: &World) -> (Vec2, Vec2) {
    let body = world.physics.body(world.sub.id).expect("the sub's body");
    (body.pos, body.vel)
}

#[test]
fn the_sub_gathers_speed_rather_than_starting_at_once() {
    let (early, _) = play(tuning("dive"), "right:6");
    let (late, _) = play(tuning("dive"), "right:120");
    let (slow, fast) = (sub(&early).1.x, sub(&late).1.x);
    assert!(
        slow > 0.0 && fast > 3.0 * slow,
        "{slow} px/s after 6 steps, {fast} after 120"
    );
}

#[test]
fn the_sub_drifts_on_when_the_thrust_stops_and_then_slows() {
    let (moving, _) = play(tuning("dive"), "right:120");
    let (drifting, _) = play(tuning("dive"), "right:120 wait:30");
    let (stopped, _) = play(tuning("dive"), "right:120 wait:360");
    let speed = sub(&moving).1.x;
    let after = sub(&drifting).1.x;
    assert!(
        after > 0.3 * speed,
        "half a second on it moves at {after} of {speed} px/s"
    );
    assert!(after < speed);
    assert!(sub(&drifting).0.x > sub(&moving).0.x + 5.0, "it drifted on");
    assert!(
        sub(&stopped).1.x.abs() < 0.5,
        "six seconds on it still moves"
    );
}

#[test]
fn the_sub_s_top_speed_is_its_thrust_over_its_drag() {
    let tuning = tuning("dive");
    let top = tuning.sub.thrust / tuning.sub.drag * PX_PER_M;
    let (world, _) = play(tuning, "down:400");
    let speed = sub(&world).1.y;
    assert!(
        (speed - top).abs() < 0.05 * top,
        "{speed} px/s, not about {top}"
    );
}

#[test]
fn the_sub_turns_its_lamp_the_way_it_last_thrust() {
    let (world, _) = play(tuning("dive"), "left:5 wait:30");
    assert!(world.sub.facing_left);
    let (world, _) = play(tuning("dive"), "left:5 right:5 down:30");
    assert!(!world.sub.facing_left);
}

#[test]
fn the_sub_cannot_fly_out_of_the_water() {
    let (world, _) = play(tuning("dive"), "up:600");
    let (pos, _) = sub(&world);
    assert!(
        pos.y > SURFACE_Y - SUB_RADIUS,
        "the sub's middle is at y {}, above the surface at {SURFACE_Y}",
        pos.y
    );
}

#[test]
fn the_sub_stops_at_the_rock() {
    let (world, _) = play(tuning("dive"), "left:600");
    let (pos, _) = sub(&world);
    // The left wall is two cells of 8 wide.
    assert!(
        (pos.x - (16.0 + SUB_RADIUS)).abs() < 1.0,
        "the sub is at x {}",
        pos.x
    );
}
