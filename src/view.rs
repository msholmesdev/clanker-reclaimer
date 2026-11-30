//! The frame: the room under a camera that follows the sub and the light that
//! reaches it, then the HUD of `hud`, drawn after the lights so it never dims.

use engine::prelude::*;
use engine::{nearest_step, step_angle};

use crate::colors::*;
use crate::dive::{BARGE, y_of};
use crate::load::{ATTACH, BAG_RADIUS, RELIC_H, RELIC_W};
use crate::sub::SUB_RADIUS;
use crate::{SURFACE_Y, World, depth_of, hud, salvage};

/// The steps of the relic's sprite, as its `rotsprite` line has them.
const RELIC_STEPS: u32 = 32;

/// The depth at which the light is the tuning's `ambient_deep`, in meters.
const DEEP: f32 = 60.0;

/// Where the crane's cable hangs, in pixels.
const CABLE_X: f32 = 124.0;

/// Steps in a glint's cycle, and how many of them a piece of salvage glints.
const GLINT_EVERY: u32 = 120;
const GLINT_FOR: u32 = 8;

/// The top of the canvas in the world: the sub in the middle, kept in the room.
pub fn camera(world: &World) -> Vec2 {
    let room_h = (world.map.height() * world.map.cell_size().1) as f32;
    let sub_y = (world.physics.body(world.sub.id)).map_or(0.0, |body| body.pos.y);
    let y = (sub_y - CANVAS_H as f32 / 2.0).clamp(0.0, room_h - CANVAS_H as f32);
    vec2(0.0, (y + 0.5).floor())
}

/// A point of the relic, from its middle before it is turned, in the world.
fn turned(middle: Vec2, angle: f32, point: Vec2) -> Vec2 {
    let (sin, cos) = trig::sin_cos(angle);
    middle + vec2(point.x * cos - point.y * sin, point.x * sin + point.y * cos)
}

/// The radius the bag is drawn at: small when empty, its body's when full.
pub fn bag_radius(world: &World) -> f32 {
    let full = (world.bag_volume() / world.tuning.bag.v_max).clamp(0.0, 1.0);
    3.0 + (BAG_RADIUS - 3.0) * full.sqrt()
}

pub fn draw(world: &World, d: &mut DrawList) {
    let camera = camera(world);
    let room_w = (world.map.width() * world.map.cell_size().0) as f32;
    let room_h = (world.map.height() * world.map.cell_size().1) as f32;
    let crane_y = y_of(world.tuning.crane.reach);
    let rating_y = y_of(world.tuning.dive.rating);

    d.clear(WATER_3);
    d.camera(camera);
    d.gradient(Rect::new(0.0, 0.0, room_w, SURFACE_Y), &[FOAM, WATER_7]);
    d.gradient(
        Rect::new(0.0, SURFACE_Y, room_w, room_h - SURFACE_Y),
        &[WATER_6, WATER_5, WATER_4, WATER_3],
    );
    d.rect(Rect::new(0.0, SURFACE_Y, room_w, 1.0), FOAM);

    // How deep the crane reaches: a dotted line across the water, and its cable.
    let mut x = 18.0;
    while x < room_w - 18.0 {
        d.rect(Rect::new(x, crane_y, 3.0, 1.0), WATER_7).tag("crane_reach", 0);
        x += 8.0;
    }
    // How deep the hull is rated: dashes in the hull's color.
    let mut x = 20.0;
    while x < room_w - 20.0 {
        d.rect(Rect::new(x, rating_y, 2.0, 1.0), HULL).tag("rating", 0);
        x += 6.0;
    }
    d.line(vec2(96.0, BARGE.y), vec2(96.0, 6.0), RUST_DARK);
    d.line(vec2(96.0, 6.0), vec2(CABLE_X, 10.0), RUST_DARK);
    d.line(vec2(CABLE_X, 10.0), vec2(CABLE_X, crane_y - 3.0), INK);
    d.rect(Rect::new(CABLE_X - 1.0, crane_y - 3.0, 3.0, 3.0), ROCK_LIGHT);
    d.rect(BARGE, RUST).tag("barge", 0);
    d.rect(Rect::new(BARGE.x, BARGE.y, BARGE.w, 1.0), RUST_LIGHT);
    d.rect(Rect::new(BARGE.x + 8.0, BARGE.y - 8.0, 18.0, 8.0), RUST_LIGHT);
    d.rect(Rect::new(BARGE.x + 11.0, BARGE.y - 6.0, 4.0, 3.0), WATER_7);

    d.tiles(&world.map).tag("room", 0);

    for piece in &world.salvage {
        let glint = (world.tick + piece.id * 37) % GLINT_EVERY < GLINT_FOR;
        if let Some(sprite) = salvage::sprite(&piece.kind) {
            d.sprite(sprite, piece.pos)
                .frame(u32::from(glint))
                .tag("salvage", piece.id);
        }
    }

    let sub = world.physics.body(world.sub.id);
    let relic = world.physics.body(world.relic.id);
    let bag = (world.bag.as_ref()).and_then(|bag| world.physics.body(bag.id));

    if let Some(relic) = relic {
        let angle = nearest_step(relic.angle, RELIC_STEPS)
            .map_or(relic.angle, |step| step_angle(step, RELIC_STEPS));
        if let Some(bag) = bag {
            let foot = bag.pos + vec2(0.0, bag_radius(world));
            for point in ATTACH {
                d.line(turned(relic.pos, angle, point), foot, INK).tag("rope", bag.id);
            }
        }
        d.sprite("relic", relic.pos)
            .rotate(relic.angle)
            .tag("relic", relic.id);
        d.debug().rect_outline(
            Rect::centered(relic.pos, RELIC_W, RELIC_H),
            Color::YELLOW,
        );
    }

    if let Some(bag) = bag {
        let radius = bag_radius(world);
        d.circle(bag.pos, radius + 1.0, INK);
        d.circle(bag.pos, radius, BAG).tag("bag", bag.id);
        d.rect(
            Rect::new(bag.pos.x - radius * 0.5, bag.pos.y - radius * 0.6, 2.0, 1.0),
            BAG_LIGHT,
        );
        d.rect(Rect::new(bag.pos.x - 1.0, bag.pos.y + radius - 1.0, 3.0, 1.0), RUST_DARK);
        d.debug().circle(bag.pos, BAG_RADIUS, Color::YELLOW.with_alpha(90));
    }

    if let Some(sub) = sub {
        // The hose, while the sub is near enough to work the bag.
        if let (Some(bag), true) = (bag, world.in_reach()) {
            d.line(sub.pos, bag.pos + vec2(0.0, bag_radius(world)), ROCK_LIGHT)
                .tag("hose", 0);
        }
        d.sprite("sub", sub.pos)
            .flip_x(world.sub.facing_left)
            .tag("sub", sub.id);
        d.debug().circle(sub.pos, SUB_RADIUS, Color::YELLOW.with_alpha(90));
        if let Some(point) = world.work_point() {
            d.debug().line(sub.pos, point, Color::CYAN);
        }
    }

    for burst in &world.bursts {
        burst.draw(d, world.tick);
    }

    // Everything above is lit; the HUD below is not.
    let deep = (depth_of(camera.y + CANVAS_H as f32 / 2.0) / DEEP).clamp(0.0, 1.0);
    let dark = world.tuning.water.ambient_deep;
    let mix = |white: u8, dark: u8| {
        (f32::from(white) + (f32::from(dark) - f32::from(white)) * deep).round() as u8
    };
    d.lights(Color::rgb(mix(255, dark.r), mix(255, dark.g), mix(255, dark.b)));
    if let Some(sub) = sub {
        let side = if world.sub.facing_left { -1.0 } else { 1.0 };
        let way = if world.sub.facing_left {
            std::f32::consts::PI
        } else {
            0.0
        };
        let lamp = sub.pos + vec2(side * 6.0, 2.0);
        d.light(lamp, world.tuning.sub.lamp_radius, Color::WHITE)
            .bands(6)
            .dither()
            .cone(way, world.tuning.sub.lamp_half_angle)
            .shadows(&world.map)
            .tag("lamp", 0);
        d.light(sub.pos, 20.0, Color::rgb(120, 120, 110)).tag("glow", 0);
    }
    if let Some(bag) = bag {
        d.light(bag.pos, 14.0, Color::rgb(110, 90, 90)).tag("bag_light", bag.id);
    }

    d.camera(vec2(0.0, 0.0));
    hud::draw(world, d);
}
