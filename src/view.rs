//! The frame: the room under a camera that follows the sub and the light that
//! reaches it, then the HUD of `hud`, drawn after the lights so it never dims.

use engine::prelude::*;
use engine::{nearest_step, step_angle};

use crate::colors::*;
use crate::crane::PULLEY;
use crate::dive::{BARGE, y_of};
use crate::load::{BAG_RADIUS, Bag, Work};
use crate::relic::turned;
use crate::sub::SUB_RADIUS;
use crate::{PX_PER_M, SURFACE_Y, World, depth_of, hud, salvage};

/// The steps of the relic's sprite, as its `rotsprite` line has them.
const RELIC_STEPS: u32 = 32;

/// The depth at which the light is the tuning's `ambient_deep`, in meters.
const DEEP: f32 = 60.0;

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

/// The frames of the bag's sprite after its first, the empty sleeve.
pub const BAG_FILLS: u32 = 7;

/// From a bag's middle to the collar its rope ties to.
const COLLAR: Vec2 = Vec2 {
    x: 0.0,
    y: BAG_RADIUS + 1.0,
};

/// Steps a bag that spills, vents or fills is drawn a pixel wider or thinner,
/// and as many at its own size.
const QUIVER: u32 = 6;

/// Steps a puff of air takes down the hose from the sub to a bag it fills.
const PUFF: u32 = 24;

/// The frame of the bag's sprite by how much of its most it holds now: the
/// empty sleeve with no air, then a fill a seventh. A bag swells as it rises,
/// since the same air is more litres under less water.
pub fn bag_frame(world: &World, bag: &Bag) -> u32 {
    let full = (world.bag_volume(bag) / world.tuning.bag.v_max).clamp(0.0, 1.0);
    (full * BAG_FILLS as f32).ceil() as u32
}

/// The columns a bag's sprite is stretched by now: wider as it spills or
/// fills, thinner as it vents, every other few steps.
pub fn bag_quiver(bag: &Bag, tick: u32) -> i32 {
    if !(tick / QUIVER).is_multiple_of(2) {
        0
    } else if bag.venting {
        -1
    } else if bag.spilling || bag.filling {
        1
    } else {
        0
    }
}

/// The frame of a cell of silt by how much of it is left: dense, loose, thin.
fn silt_frame(left: f32) -> u32 {
    if left > 0.66 {
        0
    } else if left > 0.33 {
        1
    } else {
        2
    }
}

pub fn draw(world: &World, d: &mut DrawList) {
    let camera = camera(world);
    let room_w = (world.map.width() * world.map.cell_size().0) as f32;
    let room_h = (world.map.height() * world.map.cell_size().1) as f32;
    let hook_y = y_of(world.tuning.crane.cable);
    let rating_y = y_of(world.tuning.dive.rating);

    d.clear(WATER_3);
    d.camera(camera);
    d.gradient(Rect::new(0.0, 0.0, room_w, SURFACE_Y), &[FOAM, WATER_7]);
    d.gradient(
        Rect::new(0.0, SURFACE_Y, room_w, room_h - SURFACE_Y),
        &[WATER_6, WATER_5, WATER_4, WATER_3],
    );
    d.rect(Rect::new(0.0, SURFACE_Y, room_w, 1.0), FOAM);

    // How deep the crane's hook hangs: a dotted line across the water.
    let mut x = 18.0;
    while x < room_w - 18.0 {
        d.rect(Rect::new(x, hook_y, 3.0, 1.0), WATER_7)
            .tag("crane_reach", 0);
        x += 8.0;
    }
    // How deep the hull is rated: dashes in the hull's color.
    let mut x = 20.0;
    while x < room_w - 20.0 {
        d.rect(Rect::new(x, rating_y, 2.0, 1.0), HULL)
            .tag("rating", 0);
        x += 6.0;
    }
    d.line(vec2(96.0, BARGE.y), vec2(96.0, 6.0), RUST_DARK);
    d.line(vec2(96.0, 6.0), PULLEY, RUST_DARK);
    if let Some(hook) = world.hook_point() {
        d.line(PULLEY, hook, INK).tag("cable", 0);
        let color = if world.hook_in_reach() {
            HULL_LIGHT
        } else {
            ROCK_LIGHT
        };
        d.rect(Rect::new(hook.x - 1.0, hook.y - 3.0, 3.0, 3.0), color)
            .tag("hook", 0);
    } else {
        d.line(PULLEY, vec2(PULLEY.x, SURFACE_Y - 6.0), INK)
            .tag("cable", 0);
    }
    d.rect(BARGE, RUST).tag("barge", 0);
    d.rect(Rect::new(BARGE.x, BARGE.y, BARGE.w, 1.0), RUST_LIGHT);
    d.rect(
        Rect::new(BARGE.x + 8.0, BARGE.y - 8.0, 18.0, 8.0),
        RUST_LIGHT,
    );
    d.rect(Rect::new(BARGE.x + 11.0, BARGE.y - 6.0, 4.0, 3.0), WATER_7);

    d.tiles(&world.map).tag("room", 0);
    for silt in &world.silt {
        d.sprite("silt", silt.cell.pos())
            .frame(silt_frame(silt.left))
            .tag("silt", silt.id);
    }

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
    let bags: Vec<(&Bag, Vec2)> = (world.bags.iter())
        .filter_map(|bag| Some((bag, world.physics.body(bag.id)?.pos)))
        .collect();

    if let Some(relic) = relic {
        let form = world.relic_form();
        let angle = nearest_step(relic.angle, RELIC_STEPS)
            .map_or(relic.angle, |step| step_angle(step, RELIC_STEPS));
        let taut = world.tuning.bag.rope * PX_PER_M;
        for (bag, pos) in &bags {
            if let Some(&point) = form.points.get(bag.point) {
                let tied = relic.pos + turned(point, angle);
                let collar = *pos + COLLAR;
                let slack = taut - tied.distance(*pos);
                if slack > 1.5 {
                    // A slack rope hangs in a bight, to the side its point is on.
                    let side = if point.x < 0.0 { -1.0 } else { 1.0 };
                    let bight = (tied + collar) / 2.0 + vec2(side * slack.min(6.0), 2.0);
                    d.line(tied, bight, INK).tag("rope", bag.id);
                    d.line(bight, collar, INK).tag("rope", bag.id);
                } else {
                    d.line(tied, collar, INK).tag("rope", bag.id);
                }
            }
        }
        d.sprite(form.name, relic.pos)
            .rotate(relic.angle)
            .tag("relic", relic.id);
        d.debug()
            .rect_outline(Rect::centered(relic.pos, form.w, form.h), Color::YELLOW);
    }

    for (bag, pos) in &bags {
        d.sprite("bag", *pos)
            .frame(bag_frame(world, bag))
            .stretch(bag_quiver(bag, world.tick), 0)
            .tag("bag", bag.id);
        d.debug()
            .circle(*pos, BAG_RADIUS, Color::YELLOW.with_alpha(90));
    }

    if let Some(sub) = sub {
        // The hose to the bag the sub works, or the airlift's to the silt it clears.
        match world.work() {
            Some(Work::Bag(index)) => {
                if let Some((bag, pos)) = bags.iter().find(|(bag, ..)| {
                    world
                        .bags
                        .get(index)
                        .is_some_and(|worked| worked.id == bag.id)
                }) {
                    let collar = *pos + COLLAR;
                    d.line(sub.pos, collar, ROCK_LIGHT).tag("hose", 0);
                    if bag.filling {
                        // The air on its way: two puffs down the hose.
                        for puff in 0..2 {
                            let along =
                                ((world.tick + puff * PUFF / 2) % PUFF) as f32 / PUFF as f32;
                            let at = sub.pos + (collar - sub.pos) * along;
                            d.rect(Rect::centered(at, 2.0, 2.0), FOAM).tag("puff", puff);
                        }
                    }
                }
            }
            Some(Work::Airlift(index)) if world.airlift.suction > 0.0 => {
                if let Some(silt) = world.silt.get(index) {
                    d.line(sub.pos, silt.cell.center(), SILT_LIGHT)
                        .tag("airlift", 0);
                }
            }
            _ => {}
        }
        d.sprite("sub", sub.pos)
            .flip_x(world.sub.facing_left)
            .tag("sub", sub.id);
        d.debug()
            .circle(sub.pos, SUB_RADIUS, Color::YELLOW.with_alpha(90));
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
    d.lights(Color::rgb(
        mix(255, dark.r),
        mix(255, dark.g),
        mix(255, dark.b),
    ));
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
        d.light(sub.pos, 20.0, Color::rgb(120, 120, 110))
            .tag("glow", 0);
    }
    for (bag, pos) in &bags {
        d.light(*pos, 14.0, Color::rgb(110, 90, 90))
            .tag("bag_light", bag.id);
    }

    d.camera(vec2(0.0, 0.0));
    hud::draw(world, d, camera);
}
