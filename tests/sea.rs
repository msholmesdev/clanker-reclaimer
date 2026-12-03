//! The sea as the frame draws it: the sunlight falls off down the screen, the
//! sub's lamp is dim in the sun and full in the dark, its beam shows only where
//! it is dark, the water has its rays, far walls, snow and swell, and the sub's
//! propeller turns while it moves.

mod common;

use common::{drawn, play, put_sub, tuning};
use engine::prelude::*;
use engine::{Overlay, render};
use reclaimer::dive::y_of;
use reclaimer::view::{lamp_strength, sub_frame};
use reclaimer::{SURFACE_Y, World, sea::sunlight};

/// The mean of the channels of a block of the frame.
fn brightness(frame: &Framebuffer, xs: std::ops::Range<u32>, ys: std::ops::Range<u32>) -> f32 {
    let mut sum = 0u32;
    let mut count = 0u32;
    for y in ys {
        for x in xs.clone() {
            let c = frame.pixel(x, y);
            sum += u32::from(c.r) + u32::from(c.g) + u32::from(c.b);
            count += 3;
        }
    }
    sum as f32 / count as f32
}

/// The lights of the world's frame with `tag`, by their colors.
fn lights(world: &World, tag: &str) -> Vec<Color> {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list.tagged(tag)
        .filter_map(|command| match &command.op {
            Op::Light { color, .. } => Some(*color),
            _ => None,
        })
        .collect()
}

#[test]
fn the_sunlight_falls_off_with_depth() {
    assert_eq!(sunlight(SURFACE_Y), 1.0);
    assert_eq!(sunlight(0.0), 1.0, "above the surface is full sun");
    let mut last = 1.0;
    for depth in [5.0, 15.0, 30.0, 45.0] {
        let now = sunlight(y_of(depth));
        assert!(now < last, "{now} at {depth} m is no darker than above it");
        last = now;
    }
    assert!(sunlight(y_of(60.0)) < 0.05, "{}", sunlight(y_of(60.0)));
}

#[test]
fn the_water_darkens_down_the_screen_and_more_in_the_deep() {
    // From the barge, the screen spans 0 to 25 m: its foot is darker than its
    // top, in one frame, and the seabed's water darker than both.
    // The controls' panel is closed, and the foot is read above the hint.
    let mut world = World::new(1, tuning("dive"));
    world.help = false;
    assert_eq!(drawn(&world, "sun"), 1);
    let frame = render(&world, Overlay::Off);
    let shallow = brightness(&frame, 20..110, 40..56);
    let lower = brightness(&frame, 20..110, 148..164);
    assert!(
        shallow > lower * 1.25,
        "the top of the water is {shallow}, its foot {lower}"
    );
    let mut deep = World::new(1, tuning("shaft"));
    deep.help = false;
    let deep = render(&deep, Overlay::Off);
    let seabed = brightness(&deep, 40..300, 60..90);
    assert!(
        seabed < lower * 0.6,
        "the deep's water is {seabed}, the shallows' {lower}"
    );
}

#[test]
fn the_lamp_is_dim_in_the_sun_and_full_in_the_dark() {
    assert!(lamp_strength(SURFACE_Y + 10.0) < 0.2);
    assert!(lamp_strength(y_of(60.0)) > 0.9);

    // Just under the barge its lamp is all but out, so it lights no sky; on
    // the seabed it is the full white of its color, and its beam shows.
    let shallow = World::new(1, tuning("dive"));
    let deep = World::new(1, tuning("shaft"));
    let (dim, full) = (lights(&shallow, "lamp")[0], lights(&deep, "lamp")[0]);
    assert!(dim.r < 60, "the lamp under the barge is {dim:?}");
    assert!(full.r > 230, "the lamp on the seabed is {full:?}");
    assert_eq!(drawn(&shallow, "beam"), 0, "a beam in the sunlit shallows");
    assert!(drawn(&deep, "beam") > 0, "no beam in the dark");
}

#[test]
fn the_water_has_rays_far_walls_snow_and_a_swell() {
    let world = World::new(1, tuning("dive"));
    for kind in [
        "sky", "water", "far_wall", "ray", "snow", "swell", "shallows",
    ] {
        assert!(drawn(&world, kind) > 0, "nothing tagged `{kind}` is drawn");
    }

    // The snow sinks: its flecks are not where they were a few seconds ago.
    let flecks = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.tagged("snow")
            .filter_map(|command| match &command.op {
                Op::Rect { rect, .. } => Some((rect.x, rect.y)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let (later, _) = play(tuning("dive"), "wait:240");
    assert_ne!(flecks(&world), flecks(&later));
}

#[test]
fn the_propeller_turns_while_the_sub_moves_and_leaves_a_wake() {
    for tick in 0..12 {
        assert_eq!(sub_frame(0.0, tick), 0, "it turns at rest");
    }
    let frames: Vec<u32> = (0..12).map(|tick| sub_frame(20.0, tick)).collect();
    assert!(frames.contains(&0) && frames.contains(&1), "{frames:?}");

    let mut still = World::new(1, tuning("dive"));
    put_sub(&mut still, vec2(160.0, y_of(10.0)));
    assert_eq!(drawn(&still, "wake"), 0, "a wake at rest");
    let (moving, _) = play(tuning("dive"), "right:60");
    assert!(drawn(&moving, "wake") > 0, "no wake at speed");
}
