//! The frame: the room under a camera that follows the sub, or the diver while
//! it is out, and the light that reaches it, then the HUD of `hud`, drawn after
//! the lights so it never dims.

use engine::prelude::*;
use engine::{nearest_step, step_angle};

use crate::colors::*;
use crate::crane::PULLEY;
use crate::dive::{BARGE, y_of};
use crate::diver::{DIVER_RADIUS, REEL};
use crate::load::{BAG_RADIUS, Bag, Work};
use crate::relic::turned;
use crate::sub::SUB_RADIUS;
use crate::{PX_PER_M, SURFACE_Y, World, hud, life, salvage, sea};

/// The steps of the relic's sprite, as its `rotsprite` line has them.
const RELIC_STEPS: u32 = 32;

/// From the sub's origin, facing right: its lamp's lens, its beacon, and its
/// propeller's hub. Facing left, x is `-1 - x`, as the sprite flips.
const LENS: Vec2 = Vec2 { x: 10.0, y: 3.0 };
const BEACON: Vec2 = Vec2 { x: 1.0, y: -6.0 };
const PROPELLER: Vec2 = Vec2 { x: -11.0, y: 0.0 };

/// The speed, in pixels a second, above which the propeller spins and leaves a
/// wake, and the steps a turn of it takes.
const SPINNING: f32 = 3.0;
const SPIN: u32 = 3;

/// The lamp's strength above which its beam shows in the water.
const BEAM: f32 = 0.35;

/// How far each wedge of the beam reaches, a share of the lamp's radius.
const BEAM_STEPS: [f32; 3] = [0.85, 0.5, 0.25];

/// Steps in the beacon's cycle, and how many of them it is lit.
const BEACON_EVERY: u32 = 90;
const BEACON_FOR: u32 = 10;

/// Steps a bubble of the wake lives, and how many there are at once.
const WAKE_LIFE: u32 = 36;
const WAKE: u32 = 4;

/// Steps in a glint's cycle, and how many of them a piece of salvage glints.
const GLINT_EVERY: u32 = 120;
const GLINT_FOR: u32 = 8;

/// Steps a bubble from the diver's regulator takes to rise out of sight, and
/// how many there are at once.
const BREATH_LIFE: u32 = 50;
const BREATHS: u32 = 3;

/// Steps a turn of the diver's kick takes.
const KICK: u32 = 10;

/// The top of the canvas in the world: the diver while it is out, else the
/// sub, in the middle, kept in the room.
pub fn camera(world: &World) -> Vec2 {
    let room_h = (world.map.height() * world.map.cell_size().1) as f32;
    let sub_y = world.player().map_or(0.0, |(pos, _)| pos.y);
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

/// A point of the sub's sprite, from its origin facing right, in the world.
fn on_sub(pos: Vec2, facing_left: bool, at: Vec2) -> Vec2 {
    let x = if facing_left { -1.0 - at.x } else { at.x };
    pos + vec2(x, at.y)
}

/// The frame of the sub's sprite: the propeller turns while it moves.
pub fn sub_frame(speed: f32, tick: u32) -> u32 {
    if speed > SPINNING {
        (tick / SPIN) % 2
    } else {
        0
    }
}

/// How bright the sub's lamp is at world row `y`, 0 to 1: dim where the sun
/// is bright, so it does not wash out the shallows or light the sky, and full
/// in the dark.
pub fn lamp_strength(y: f32) -> f32 {
    (1.0 - 0.9 * sea::sunlight(y)).clamp(0.0, 1.0)
}

/// The lamp's beam in the open water, drawn under the room, the relic and
/// the bags, so it lights only water and they are lit by the lamp alone: nested
/// wedges, each its own run so each steps the water a shade lighter, brightest
/// at the lens, which the lamp's own light then fades with distance. Only where
/// the lamp is strong enough to show.
fn beam(world: &World, d: &mut DrawList, pos: Vec2) {
    if lamp_strength(pos.y) <= BEAM {
        return;
    }
    let lens = on_sub(pos, world.sub.facing_left, LENS);
    let half = world.tuning.sub.lamp_half_angle;
    let side = if world.sub.facing_left { -1.0 } else { 1.0 };
    for (i, share) in BEAM_STEPS.iter().enumerate() {
        let reach = world.tuning.sub.lamp_radius * share;
        let ray = |angle: f32| {
            let (sin, cos) = engine::trig::sin_cos(angle);
            lens + vec2(side * cos, sin) * reach
        };
        for (from, to) in [(-half, 0.0), (0.0, half)] {
            d.triangle(lens, ray(from), ray(to), FOAM)
                .blend(Blend::Lighter)
                .tag("beam", i as u32);
        }
        // Nothing, in the normal blend, to end the run.
        d.rect(Rect::new(lens.x, lens.y, 0.0, 0.0), FOAM.with_alpha(0));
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
    let hook_y = y_of(world.hook_depth());
    let rating_y = y_of(world.tuning.dive.rating);

    d.camera(camera);
    sea::draw_back(d, camera, vec2(room_w, room_h), world.tick);
    if let Some(sub) = world.physics.body(world.sub.id) {
        beam(world, d, sub.pos);
    }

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
    let player_pos = world.player().map(|(pos, _)| pos);
    life::draw_kelp(world, d, player_pos);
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

    life::draw_swimmers(world, d);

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

    let diver = world.physics.body(world.diver.id);
    if let Some(diver) = diver {
        draw_diver(world, d, diver.pos, diver.vel);
    }
    if let Some((worker, _)) = world.player() {
        // The hose to the bag the sub or the diver works, or the airlift's to the
        // silt the sub clears.
        let sub = PlayerAt { pos: worker };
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
    }
    if let Some(sub) = sub {
        let speed = sub.vel.length();
        if speed > SPINNING {
            // The wake: bubbles off the propeller that fall behind and rise.
            let behind = sub.vel / -speed;
            let hub = on_sub(sub.pos, world.sub.facing_left, PROPELLER);
            for bubble in 0..WAKE {
                let age = (world.tick + bubble * WAKE_LIFE / WAKE) % WAKE_LIFE;
                let a = age as f32;
                let drift = if bubble % 2 == 0 { 1.0 } else { -1.0 };
                let at = hub + behind * a * 0.5 + vec2(drift * a * 0.08, -a * 0.25);
                let color = if age < WAKE_LIFE / 2 { FOAM } else { WATER_7 };
                d.rect(Rect::centered(at, 1.0, 1.0), color)
                    .tag("wake", bubble);
            }
        }
        d.sprite("sub", sub.pos)
            .frame(sub_frame(speed, world.tick))
            .flip_x(world.sub.facing_left)
            .tag("sub", sub.id);
        d.debug()
            .circle(sub.pos, SUB_RADIUS, Color::YELLOW.with_alpha(90));
    }

    for burst in &world.bursts {
        burst.draw(d, world.tick);
    }

    // Everything above is lit: the deep's ambient, the sun from above, and
    // the sub's lamp. The lamp's lens and beacon after it shine, and the HUD
    // after them is not lit.
    d.lights(world.tuning.water.ambient_deep);
    sea::light_sun(d, camera, world.tuning.water.ambient_deep);
    let scaled = |color: Color, by: f32| {
        let at = |c: u8| (f32::from(c) * by).round() as u8;
        Color::rgb(at(color.r), at(color.g), at(color.b))
    };
    if let Some(sub) = sub {
        let way = if world.sub.facing_left {
            std::f32::consts::PI
        } else {
            0.0
        };
        let strength = lamp_strength(sub.pos.y);
        let lens = on_sub(sub.pos, world.sub.facing_left, LENS);
        d.light(
            lens,
            world.tuning.sub.lamp_radius,
            scaled(Color::rgb(255, 246, 222), strength),
        )
        .bands(6)
        .dither()
        .cone(way, world.tuning.sub.lamp_half_angle)
        .shadows(&world.map)
        .tag("lamp", 0);
        d.light(sub.pos, 22.0, scaled(Color::rgb(120, 120, 110), strength))
            .tag("glow", 0);
    }
    if let Some(diver) = diver {
        // The diver's torch: a little light around it, so it shows in the dark.
        let strength = lamp_strength(diver.pos.y);
        d.light(diver.pos, 26.0, scaled(Color::rgb(170, 160, 140), strength))
            .tag("torch", 0);
    }
    for (bag, pos) in &bags {
        let strength = lamp_strength(pos.y);
        d.light(*pos, 14.0, scaled(Color::rgb(110, 90, 90), strength))
            .tag("bag_light", bag.id);
    }
    life::light_jellies(world, d);
    life::draw_glints(world, d);
    if let Some(sub) = sub {
        let lens = on_sub(sub.pos, world.sub.facing_left, LENS);
        d.rect(Rect::centered(lens, 1.0, 1.0), FOAM).tag("lens", 0);
        if world.tick % BEACON_EVERY < BEACON_FOR {
            let beacon = on_sub(sub.pos, world.sub.facing_left, BEACON);
            d.rect(Rect::centered(beacon, 1.0, 1.0), HULL_LIGHT)
                .tag("beacon", 0);
            d.circle(beacon, 2.0, HULL_LIGHT.with_alpha(70))
                .blend(Blend::Add)
                .tag("beacon", 1);
        }
    }

    d.camera(vec2(0.0, 0.0));
    hud::draw(world, d, camera);
}

/// Where the one working is, for the hose and the airlift's line.
struct PlayerAt {
    pos: Vec2,
}

/// The frame of the diver: kicking while it swims, upright while it is still.
pub fn diver_frame(speed: f32, tick: u32) -> u32 {
    if speed > SPINNING {
        (tick / KICK) % 2
    } else {
        2
    }
}

/// The diver, its hose from the boat's reel and the bubbles of its breath.
fn draw_diver(world: &World, d: &mut DrawList, pos: Vec2, vel: Vec2) {
    // The hose: from the reel to the diver while it reaches, else hanging
    // from the reel toward it, as long as it is.
    let hose = world.tuning.diver.hose * PX_PER_M;
    let apart = pos - REEL;
    let (end, color) = if apart.length() <= hose {
        (pos, STONE)
    } else {
        (REEL + apart / apart.length() * hose, ROCK_LIGHT)
    };
    let sag = vec2(0.0, (apart.length().min(hose) * 0.15).min(20.0));
    let middle = (REEL + end) / 2.0 + sag;
    d.line(REEL, middle, color).tag("diver_hose", 0);
    d.line(middle, end, color).tag("diver_hose", 1);

    // Its breath: bubbles off its regulator that rise and wobble.
    let head = pos + vec2(if world.diver.facing_left { -3.0 } else { 3.0 }, -2.0);
    for bubble in 0..BREATHS {
        let age = (world.tick + bubble * BREATH_LIFE / BREATHS) % BREATH_LIFE;
        let a = age as f32;
        let wobble = if (age / 6).is_multiple_of(2) {
            0.0
        } else {
            1.0
        };
        let at = head + vec2(wobble, -a * 0.4);
        if at.y > crate::SURFACE_Y {
            d.rect(Rect::centered(at, 1.0, 1.0), FOAM)
                .tag("breath", bubble);
        }
    }

    // Until its sprite is drawn: a suit, a tank on its back, a head and fins.
    let frame = diver_frame(vel.length(), world.tick);
    let side = if world.diver.facing_left { -1.0 } else { 1.0 };
    let id = world.diver.id;
    if frame == 2 {
        d.rect(Rect::centered(pos, 3.0, 7.0), INK).tag("diver", id);
        d.rect(
            Rect::centered(pos + vec2(-side * 2.0, 0.0), 2.0, 4.0),
            HULL_LIGHT,
        )
        .tag("diver", id);
        d.rect(Rect::centered(pos + vec2(0.0, -4.0), 3.0, 2.0), HULL)
            .tag("diver", id);
    } else {
        let fins = if frame == 0 { -1.0 } else { 1.0 };
        d.rect(Rect::centered(pos, 8.0, 3.0), INK).tag("diver", id);
        d.rect(
            Rect::centered(pos + vec2(-side, -2.0), 4.0, 2.0),
            HULL_LIGHT,
        )
        .tag("diver", id);
        d.rect(Rect::centered(pos + vec2(side * 5.0, -1.0), 2.0, 2.0), HULL)
            .tag("diver", id);
        d.rect(Rect::centered(pos + vec2(-side * 5.0, fins), 3.0, 1.0), INK)
            .tag("diver", id);
    }
    d.debug()
        .circle(pos, DIVER_RADIUS, Color::YELLOW.with_alpha(90));
}
