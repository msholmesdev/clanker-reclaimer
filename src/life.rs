//! The sea's life, for show: nothing here touches the sub, the load or a body
//! of the physics, and nothing collides.
//!
//! - Fish swim in schools, each round its home on a slow loop, a fish to a
//!   place in the school's shape. A fish the sub comes near darts away from it,
//!   then rejoins its school. They are state, since a dart has to carry on.
//! - Kelp grows up from the tops of rock, sways, and leans away from the sub.
//! - Jellyfish drift and pulse in the deep, each with a glow of its own.
//!
//! Where each is goes in the state when the world is made, from the map and
//! the seed but not the world's `rng`, so the game's own rolls are as before.

use engine::prelude::*;
use engine::trig;
use serde::{Deserialize, Serialize};

use crate::colors::*;
use crate::{PX_PER_M, SURFACE_Y, World, depth_of};

/// The kinds of fish, by their sprites, and the depths in meters each lives
/// below: minnows in the sunlit water, stripers under them, lanterns deepest.
pub const FISH: [(&str, f32); 3] = [("minnow", 0.0), ("striper", 20.0), ("lantern", 42.0)];

/// How far a school's loop goes from its home, across and down, in pixels.
const LOOP: Vec2 = Vec2 { x: 44.0, y: 14.0 };

/// How far a fish's place in its school is from the school's middle, at most.
const SPREAD: Vec2 = Vec2 { x: 14.0, y: 6.0 };

/// Pixels of open water a school's home keeps round its loop.
const ROOM_ROUND: f32 = 10.0;

/// How hard a fish is pulled to its place, a second squared, and how much of
/// its speed the water takes a second.
const PULL: f32 = 2.0;
const DRAG: f32 = 1.2;

/// Steps a startled fish keeps darting after the sub has gone.
const STARTLED: u32 = 50;

/// Fish nearer than this to each other, in pixels, push apart.
const APART: f32 = 5.0;

/// From a lantern's middle to its lure, facing right.
pub const LURE: Vec2 = Vec2 { x: 3.0, y: -2.0 };

/// Kelp: the pixels between the fronds of a stalk, the fewest and most fronds,
/// and how near the sub, in pixels, it leans away.
const FROND: f32 = 4.0;
const FRONDS: (u32, u32) = (3, 8);
const KELP_LEANS: f32 = 30.0;

/// The deepest kelp grows, in meters, and how near the relic's and the silt's
/// places it does not, in pixels, so it never hides the dig.
const KELP_DEEPEST: f32 = 50.0;
const KELP_CLEAR: f32 = 40.0;

/// Jellyfish live below this depth, in meters.
const JELLY_BELOW: f32 = 30.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct School {
    /// The middle of its loop.
    pub home: Vec2,
    /// Its kind, an index of `FISH`.
    pub kind: u32,
    /// Where on its loop it starts, in radians.
    pub phase: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fish {
    pub pos: Vec2,
    /// Pixels a second.
    pub vel: Vec2,
    /// Its school, an index of `Life::schools`.
    pub school: u32,
    /// Its place in the school, from the school's middle.
    pub place: Vec2,
    /// Steps it goes on darting.
    pub startled: u32,
    pub facing_left: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Kelp {
    /// The foot of its stalk, on the top of the rock.
    pub foot: Vec2,
    pub fronds: u32,
    pub phase: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Jelly {
    /// The middle of its drift.
    pub home: Vec2,
    pub phase: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Life {
    pub schools: Vec<School>,
    pub fish: Vec<Fish>,
    pub kelp: Vec<Kelp>,
    pub jellies: Vec<Jelly>,
}

/// A number from 0 to 1 for `i` and `salt` of the seed, the same everywhere.
fn roll(seed: u64, i: u32, salt: u32) -> f32 {
    let mut h = seed ^ (u64::from(i) << 32 | u64::from(salt)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^= h >> 33;
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// Whether a box of the room is all open water.
fn open(map: &Map, rect: Rect) -> bool {
    rect.y > SURFACE_Y + 4.0
        && (map.cells_in(rect).iter()).all(|(cell, kind)| *kind == "water" && !map.is_solid(*cell))
        && rect.right() < (map.width() * map.cell_size().0) as f32
        && rect.bottom() < (map.height() * map.cell_size().1) as f32
}

/// The kind of fish that lives at a depth in meters.
pub fn kind_at(depth: f32) -> u32 {
    FISH.iter()
        .rposition(|&(_, below)| depth >= below)
        .unwrap_or(0) as u32
}

/// The sea's life for a room, from the seed. `keep_clear` are places, the
/// relic's and the silt's, where no kelp grows.
pub fn place(map: &Map, tuning: &LifeTuning, seed: u64, keep_clear: &[Vec2]) -> Life {
    let (cw, ch) = map.cell_size();
    let (cw, ch) = (cw as f32, ch as f32);
    let cells = |row: u32| (0..map.width()).map(move |col| Cell::new(col, row));
    let all = (0..map.height()).flat_map(cells);

    // Schools: homes in open water with room for their loop, apart from each
    // other, tried in an order the seed picks.
    let mut homes: Vec<(f32, Vec2)> = all
        .clone()
        .filter_map(|cell| {
            let home = map.cell_rect(cell).center();
            let round = Rect::centered(
                home,
                2.0 * (LOOP.x + ROOM_ROUND),
                2.0 * (LOOP.y + ROOM_ROUND),
            );
            open(map, round).then_some((roll(seed, cell.col << 16 | cell.row, 1), home))
        })
        .collect();
    homes.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut schools: Vec<School> = Vec::new();
    for (_, home) in homes {
        if schools.len() as u32 >= tuning.schools {
            break;
        }
        if (schools.iter()).all(|school| school.home.distance(home) > 3.0 * LOOP.y + LOOP.x) {
            let i = schools.len() as u32;
            schools.push(School {
                home,
                kind: kind_at(depth_of(home.y)),
                phase: roll(seed, i, 2) * std::f32::consts::TAU,
            });
        }
    }

    let mut fish = Vec::new();
    for (s, school) in schools.iter().enumerate() {
        for f in 0..tuning.school_size {
            let i = s as u32 * 100 + f;
            let place = vec2(
                (2.0 * roll(seed, i, 3) - 1.0) * SPREAD.x,
                (2.0 * roll(seed, i, 4) - 1.0) * SPREAD.y,
            );
            fish.push(Fish {
                pos: loop_at(school, 0) + place,
                vel: Vec2::ZERO,
                school: s as u32,
                place,
                startled: 0,
                facing_left: roll(seed, i, 5) < 0.5,
            });
        }
    }

    // Kelp: on open water over the tops of rock, some of them.
    let kelp = all
        .clone()
        .filter_map(|cell| {
            let below = Cell::new(cell.col, cell.row + 1);
            let rect = map.cell_rect(cell);
            let foot = vec2(rect.center().x, rect.bottom());
            let grows = map.kind(cell) == Some("water")
                && cell.row + 1 < map.height()
                && map.is_solid(below)
                && depth_of(foot.y) < KELP_DEEPEST
                && keep_clear.iter().all(|at| at.distance(foot) > KELP_CLEAR)
                && roll(seed, cell.col << 16 | cell.row, 6) < tuning.kelp;
            let i = cell.col << 16 | cell.row;
            let span = FRONDS.1 - FRONDS.0;
            grows.then(|| Kelp {
                foot: foot + vec2((roll(seed, i, 7) - 0.5) * (cw - 2.0), 0.0),
                fronds: FRONDS.0 + (roll(seed, i, 8) * (span + 1) as f32) as u32 % (span + 1),
                phase: roll(seed, i, 9) * std::f32::consts::TAU,
            })
        })
        .collect();

    // Jellyfish: in open deep water.
    let mut deep: Vec<(f32, Vec2)> = all
        .filter_map(|cell| {
            let home = map.cell_rect(cell).center();
            let round = Rect::centered(home, 4.0 * cw, 4.0 * ch);
            (depth_of(home.y) > JELLY_BELOW && open(map, round))
                .then_some((roll(seed, cell.col << 16 | cell.row, 10), home))
        })
        .collect();
    deep.sort_by(|a, b| a.0.total_cmp(&b.0));
    let jellies = (deep.iter().take(tuning.jellies as usize).enumerate())
        .map(|(i, &(_, home))| Jelly {
            home,
            phase: roll(seed, i as u32, 11) * std::f32::consts::TAU,
        })
        .collect();

    Life {
        schools,
        fish,
        kelp,
        jellies,
    }
}

/// Where a school's middle is on its loop at a step.
pub fn loop_at(school: &School, tick: u32) -> Vec2 {
    let t = tick as f32 / 60.0;
    school.home
        + vec2(
            LOOP.x * trig::sin(t * 0.11 + school.phase),
            LOOP.y * trig::sin(t * 0.23 + school.phase * 1.3),
        )
}

impl World {
    /// The fish swim a step: each to its place in its school, apart from its
    /// neighbors, and away from the sub while it is near or they are startled.
    pub(crate) fn swim(&mut self) {
        let tuning = &self.tuning.life;
        let cruise = tuning.cruise * PX_PER_M;
        let dart = tuning.dart * PX_PER_M;
        let wary = tuning.wary * PX_PER_M;
        // They dart from the diver while it is out, else from the sub.
        let sub = self.player().map(|(pos, _)| pos);
        let room = vec2(
            (self.map.width() * self.map.cell_size().0) as f32,
            (self.map.height() * self.map.cell_size().1) as f32,
        );
        let others: Vec<(u32, Vec2)> = (self.life.fish.iter())
            .map(|fish| (fish.school, fish.pos))
            .collect();
        let tick = self.tick;
        for (i, fish) in self.life.fish.iter_mut().enumerate() {
            let Some(school) = self.life.schools.get(fish.school as usize) else {
                continue;
            };
            let goal = loop_at(school, tick) + fish.place;
            let mut push = (goal - fish.pos) * PULL - fish.vel * DRAG;
            for (j, &(other_school, other)) in others.iter().enumerate() {
                let apart = fish.pos - other;
                let near = apart.length();
                if j != i && other_school == fish.school && near < APART && near > 0.0 {
                    push += apart / near * (APART - near) * 12.0;
                }
            }
            if let Some(sub) = sub {
                let away = fish.pos - sub;
                let near = away.length();
                if near < wary {
                    fish.startled = STARTLED;
                    let way = if near > 0.0 {
                        away / near
                    } else {
                        vec2(1.0, 0.0)
                    };
                    push += way * dart * 6.0 * (1.0 - near / wary + 0.3);
                }
            }
            // Ahead of it rock or air: turn for its place.
            let ahead = fish.pos + fish.vel * 0.4;
            let blocked = ahead.y < SURFACE_Y + 3.0
                || self
                    .map
                    .cell_at(ahead)
                    .is_none_or(|cell| self.map.is_solid(cell));
            if blocked {
                let back = goal - fish.pos;
                let length = back.length().max(1.0);
                push += back / length * dart * 4.0 - fish.vel * 3.0;
            }
            fish.vel += push * DT;
            let top = if fish.startled > 0 { dart } else { cruise };
            let speed = fish.vel.length();
            if speed > top {
                fish.vel *= top / speed;
            }
            // It swims round rock, a way at a time: a way that would take it
            // into rock or out of the water it turns back from.
            let water = |at: Vec2| {
                at.y >= SURFACE_Y + 2.0
                    && (self.map.cell_at(at)).is_some_and(|cell| !self.map.is_solid(cell))
            };
            let step = fish.vel * DT;
            if water(fish.pos + vec2(step.x, 0.0)) {
                fish.pos.x += step.x;
            } else {
                fish.vel.x *= -0.3;
            }
            if water(fish.pos + vec2(0.0, step.y)) {
                fish.pos.y += step.y;
            } else {
                fish.vel.y *= -0.3;
            }
            fish.pos = vec2(
                fish.pos.x.clamp(1.0, room.x - 1.0),
                fish.pos.y.clamp(SURFACE_Y + 2.0, room.y - 1.0),
            );
            if fish.vel.x.abs() > 2.0 {
                fish.facing_left = fish.vel.x < 0.0;
            }
            fish.startled = fish.startled.saturating_sub(1);
        }
    }
}

/// The frame of a fish's sprite: its tail beats, faster as it darts.
pub fn fish_frame(fish: &Fish, index: u32, tick: u32) -> u32 {
    let beat = if fish.startled > 0 { 3 } else { 9 };
    ((tick + index * 5) / beat) % 2
}

/// A point of a fish's sprite, from its origin facing right, in the world.
fn on_fish(fish: &Fish, at: Vec2) -> Vec2 {
    let x = if fish.facing_left { -1.0 - at.x } else { at.x };
    fish.pos + vec2(x, at.y)
}

/// Where a jellyfish is at a step: it rises as it pulses and sinks between,
/// and wanders a little across.
pub fn jelly_at(jelly: &Jelly, tick: u32) -> Vec2 {
    let t = tick as f32 / 60.0;
    jelly.home
        + vec2(
            8.0 * trig::sin(t * 0.13 + jelly.phase),
            10.0 * trig::sin(t * 0.31 + jelly.phase),
        )
}

/// The frame of a jellyfish: open, then shut, as it pulses.
pub fn jelly_frame(jelly: &Jelly, tick: u32) -> u32 {
    let t = tick as f32 / 60.0;
    let pulse = trig::sin(t * 2.2 + jelly.phase * 3.0);
    if pulse > 0.4 {
        1
    } else if pulse > -0.4 {
        2
    } else {
        0
    }
}

/// The kelp, drawn after the room: each stalk a line from frond to frond,
/// swaying more toward its tip and leaning away from the sub, a frond at each
/// joint on alternate sides and a float at its tip.
pub fn draw_kelp(world: &World, d: &mut DrawList, sub: Option<Vec2>) {
    let t = world.tick as f32 / 60.0;
    for (k, kelp) in world.life.kelp.iter().enumerate() {
        let lean = sub.map_or(0.0, |sub| {
            let mid = kelp.foot - vec2(0.0, kelp.fronds as f32 * FROND / 2.0);
            let away = mid - sub;
            let near = away.length();
            if near < KELP_LEANS && near > 0.0 {
                away.x.signum() * (1.0 - near / KELP_LEANS) * 1.6
            } else {
                0.0
            }
        });
        let mut last = kelp.foot;
        for j in 1..=kelp.fronds {
            let up = j as f32;
            let sway = trig::sin(t * 0.9 + kelp.phase + up * 0.45) * 0.35 * up + lean * up;
            let at = kelp.foot + vec2(sway, -up * FROND);
            d.line(last, at, KELP).tag("kelp", k as u32);
            if j < kelp.fronds {
                d.sprite("frond", at)
                    .flip_x((j + k as u32).is_multiple_of(2))
                    .tag("kelp", k as u32);
            } else {
                d.rect(Rect::centered(at, 2.0, 2.0), KELP_LIGHT)
                    .tag("kelp", k as u32);
            }
            last = at;
        }
    }
}

/// The fish and the jellyfish, drawn before the lights.
pub fn draw_swimmers(world: &World, d: &mut DrawList) {
    for jelly in &world.life.jellies {
        d.sprite("jelly", jelly_at(jelly, world.tick))
            .frame(jelly_frame(jelly, world.tick))
            .tag("jelly", 0);
    }
    for (i, fish) in world.life.fish.iter().enumerate() {
        let Some(school) = world.life.schools.get(fish.school as usize) else {
            continue;
        };
        let (name, _) = FISH[school.kind as usize % FISH.len()];
        d.sprite(name, fish.pos)
            .frame(fish_frame(fish, i as u32, world.tick))
            .flip_x(fish.facing_left)
            .tag("fish", i as u32);
    }
}

/// The jellyfish's own glow, in the open light layer.
pub fn light_jellies(world: &World, d: &mut DrawList) {
    for (i, jelly) in world.life.jellies.iter().enumerate() {
        d.light(jelly_at(jelly, world.tick), 15.0, Color::rgb(40, 115, 125))
            .tag("jelly_glow", i as u32);
    }
}

/// What shines after the lights: the lanterns' lures.
pub fn draw_glints(world: &World, d: &mut DrawList) {
    for (i, fish) in world.life.fish.iter().enumerate() {
        let lantern = (world.life.schools.get(fish.school as usize))
            .is_some_and(|school| FISH[school.kind as usize % FISH.len()].0 == "lantern");
        if lantern {
            d.rect(Rect::centered(on_fish(fish, LURE), 1.0, 1.0), GLOW)
                .tag("lure", i as u32);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LifeTuning {
    /// Schools of fish in the room.
    pub schools: u32,
    /// Fish in each school.
    pub school_size: u32,
    /// Meters a second a fish swims at most, and darts at most.
    pub cruise: f32,
    pub dart: f32,
    /// Meters: a fish the sub comes this near darts away.
    pub wary: f32,
    /// The share of the tops of rock that grow kelp.
    pub kelp: f32,
    /// Jellyfish in the deep.
    pub jellies: u32,
}
