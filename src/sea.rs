//! The sea as the frame draws it: the sky, the water whose color is its depth,
//! the far walls of the canyon behind the room, the sun's rays, the snow that
//! drifts in the water, the surface's swell, and the sunlight, which falls off
//! down the screen. None of it is state: each is worked from the step count and
//! the camera, so it costs nothing to keep and is the same in `sim` and `play`.

use engine::pattern::noise_value;
use engine::prelude::*;
use engine::trig;

use crate::SURFACE_Y;
use crate::colors::*;

/// How far above the surface the sun's light is centered, and how far it
/// reaches from there, in pixels: it is all but gone at 60 m.
const SUN_ABOVE: f32 = 150.0;
const SUN_REACH: f32 = 540.0;

/// How fast the far walls scroll, a share of the camera.
const FAR: f32 = 0.5;

/// Snow: how many flecks in the near layer and the far one, and how fast the
/// far one scrolls.
const SNOW_NEAR: u32 = 90;
const SNOW_FAR: u32 = 70;
const SNOW_FAR_SCROLL: f32 = 0.6;

/// The sun's rays: where each comes down, how wide it is at the surface, and
/// how far it reaches, in pixels.
const RAYS: [(f32, f32, f32); 6] = [
    (28.0, 10.0, 150.0),
    (70.0, 16.0, 210.0),
    (128.0, 8.0, 130.0),
    (170.0, 14.0, 190.0),
    (232.0, 10.0, 160.0),
    (278.0, 18.0, 220.0),
];

/// How far a ray leans to the right for each pixel it goes down.
const RAY_LEAN: f32 = 0.3;

/// The sun's falloff as a light's, at a distance of `t` of its reach.
fn falloff(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let u = 1.0 - t * t;
    u * u
}

/// The share of the surface's sunlight that reaches world row `y`: 1 at the
/// surface and above it, nothing below 60 m.
pub fn sunlight(y: f32) -> f32 {
    let at = |y: f32| falloff((y - SURFACE_Y + SUN_ABOVE) / SUN_REACH);
    (at(y.max(SURFACE_Y)) / at(SURFACE_Y)).clamp(0.0, 1.0)
}

/// A number from 0 to 1 for `i` of `salt`, the same on every machine.
fn roll(i: u32, salt: u32) -> f32 {
    let mut h = u64::from(i) << 32 | u64::from(salt);
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^= h >> 33;
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// Everything behind the room, in the world under its camera: the sky, the
/// water, the far walls, the rays, the snow and the surface.
pub fn draw_back(d: &mut DrawList, camera: Vec2, room: Vec2, tick: u32) {
    d.clear(WATER_3);
    d.gradient(
        Rect::new(0.0, 0.0, room.x, SURFACE_Y + 2.0),
        &[WATER_6, WATER_7, WATER_7, FOAM],
    )
    .tag("sky", 0);
    d.gradient(
        Rect::new(0.0, SURFACE_Y + 2.0, room.x, room.y - SURFACE_Y - 2.0),
        &[
            WATER_6, WATER_5, WATER_4, WATER_3, WATER_3, WATER_2, WATER_2,
        ],
    )
    .tag("water", 0);

    far_walls(d, room);
    rays(d, tick);
    snow(d, camera, room, tick);
    surface(d, room, tick);
}

/// The canyon's far walls: a silhouette a shade darker than the water down
/// each side, scrolling at half the camera's speed.
fn far_walls(d: &mut DrawList, room: Vec2) {
    d.parallax(vec2(FAR, FAR));
    let bottom = SURFACE_Y + CANVAS_H as f32 + (room.y - CANVAS_H as f32) * FAR + 8.0;
    for (side, top, seed) in [(0.0, 64.0, 11), (1.0, 96.0, 23)] {
        let reach = |y: f32| {
            let n = noise_value(i64::from(seed), y as i64, 48, 3, seed as u32) as f32 / 65535.0;
            // The top slopes in from the wall, so it does not end in a shelf.
            let rise = ((y - top) / 40.0).clamp(0.0, 1.0);
            (18.0 + 46.0 * n) * rise
        };
        let x_of = |w: f32| if side == 0.0 { w } else { room.x - w };
        let edge = x_of(0.0);
        let mut y = top;
        while y < bottom {
            let next = y + 6.0;
            let (a, b) = (vec2(x_of(reach(y)), y), vec2(x_of(reach(next)), next));
            d.triangle(vec2(edge, y), a, b, INK)
                .blend(Blend::Darker)
                .tag("far_wall", 0);
            d.triangle(vec2(edge, y), b, vec2(edge, next), INK)
                .blend(Blend::Darker)
                .tag("far_wall", 0);
            y = next;
        }
    }
    d.parallax(vec2(1.0, 1.0));
}

/// The sun's rays: pale wedges down from the surface that lean, sway and fade
/// with depth, each a long faint one with a shorter one inside it.
fn rays(d: &mut DrawList, tick: u32) {
    for (i, &(x, width, reach)) in RAYS.iter().enumerate() {
        let phase = tick as f32 / 170.0 + i as f32 * 1.7;
        let sway = 5.0 * trig::sin(phase);
        let breathe = 1.0 + 0.25 * trig::sin(phase * 1.6 + 0.8);
        for (share, alpha) in [(1.0, 16), (0.55, 18)] {
            let reach = reach * share * breathe;
            let left = x + sway;
            let tip = vec2(left + width / 2.0 + reach * RAY_LEAN, SURFACE_Y + reach);
            d.polygon(
                &[
                    vec2(left, SURFACE_Y + 1.0),
                    vec2(left + width * share.max(0.7), SURFACE_Y + 1.0),
                    tip,
                ],
                FOAM.with_alpha(alpha),
            )
            .tag("ray", i as u32);
        }
    }
}

/// Snow: flecks that sink slowly and wander, a near layer and a fainter far
/// one. Under the lights the deep ones show only in the lamp.
fn snow(d: &mut DrawList, camera: Vec2, room: Vec2, tick: u32) {
    let t = tick as f32 / 60.0;
    for (layer, count, scroll, color) in [
        (0, SNOW_FAR, SNOW_FAR_SCROLL, WATER_5),
        (1, SNOW_NEAR, 1.0, WATER_7),
    ] {
        d.parallax(vec2(scroll, scroll));
        let top = SURFACE_Y + 6.0;
        let span =
            SURFACE_Y + (room.y - SURFACE_Y) * scroll + CANVAS_H as f32 * (1.0 - scroll) - top;
        let view = camera.y * scroll;
        for i in 0..count {
            let salt = layer * 1000;
            let sink = 1.5 + 3.0 * roll(i, salt + 1);
            let y = top + (roll(i, salt + 2) * span + t * sink) % span;
            if y < view - 2.0 || y > view + CANVAS_H as f32 + 2.0 {
                continue;
            }
            let wander = 2.0 * trig::sin(t * (0.4 + roll(i, salt + 3)) + roll(i, salt + 4) * 6.3);
            let x = roll(i, salt + 5) * room.x + wander;
            d.rect(Rect::new(x, y, 1.0, 1.0), color).tag("snow", layer);
        }
    }
    d.parallax(vec2(1.0, 1.0));
}

/// The surface: a swell of water with a crest of foam along it, a pixel
/// above or below the surface's row, and a band of light just under it.
fn surface(d: &mut DrawList, room: Vec2, tick: u32) {
    let phase = tick as f32 / 22.0;
    let crest = |x: f32| {
        let swell = trig::sin(x / 13.0 + phase) + 0.5 * trig::sin(x / 6.0 - phase * 1.3);
        vec2(x, SURFACE_Y + (swell * 0.8).round())
    };
    let under = SURFACE_Y + 3.0;
    let mut x = 0.0;
    while x < room.x {
        let (a, b) = (crest(x), crest(x + 4.0));
        d.triangle(a, b, vec2(b.x, under), WATER_6).tag("swell", 0);
        d.triangle(a, vec2(b.x, under), vec2(a.x, under), WATER_6)
            .tag("swell", 0);
        x += 4.0;
    }
    d.gradient(
        Rect::new(0.0, SURFACE_Y, room.x, 10.0),
        &[FOAM, FOAM.with_alpha(0)],
    )
    .blend(Blend::Lighter)
    .tag("shallows", 0);
    let mut x = 0.0;
    while x < room.x {
        d.line(crest(x), crest(x + 4.0), FOAM).tag("swell", 1);
        x += 4.0;
    }
}

/// The sunlight, after the lights are opened: one light high over the surface
/// that brings the deep ambient up to white at the surface, so the light falls
/// off down the screen and not by the screen.
pub fn light_sun(d: &mut DrawList, camera: Vec2, ambient: Color) {
    let peak = falloff(SUN_ABOVE / SUN_REACH);
    let channel = |a: u8| ((255.0 - f32::from(a)) / peak).round().min(255.0) as u8;
    d.light(
        vec2(camera.x + CANVAS_W as f32 / 2.0, SURFACE_Y - SUN_ABOVE),
        SUN_REACH,
        Color::rgb(channel(ambient.r), channel(ambient.g), channel(ambient.b)),
    )
    .bands(16)
    .dither()
    .tag("sun", 0);
}
