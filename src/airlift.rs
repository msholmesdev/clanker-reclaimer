//! Silt and the airlift that clears it. Silt lies in cells of the map's `silt`
//! places, each a fixed body until it is cleared, and it covers what is buried:
//! a bag cannot be rigged to an attach point under it.
//!
//! Held, `a` builds the airlift's suction from none to full; let go, it falls
//! away fast. Its nozzle is on the cell it works, and it draws silt off that
//! cell and the cells round it, all of its pull on that cell and less out to
//! none at `bite`, so a sweep eats a swath of the mound. The airlift spends air
//! by its suction. Silt next to the relic has to be cleared gently: a pull on it
//! above `gentle` scours the relic and costs condition. So the silt touching
//! the relic is pulsed, or drawn off from a cell out where the pull is weaker,
//! and away from it the airlift is held.
//!
//! The diver fans silt by hand the same way, slower and with a smaller reach,
//! and never scours.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::colors::{HULL, INK, ROCK_LIGHT, SILT, SILT_DARK, SILT_LIGHT, STONE_LIGHT};
use crate::load::{Work, distance_to};
use crate::view::on_sub;
use crate::{Event, PX_PER_M, World};

/// Steps between two puffs of the silt the airlift draws up.
pub(crate) const PLUME_EVERY: u32 = 6;

/// How much faster suction falls away than it builds.
const FALL: f32 = 3.0;

/// The sub's arm, which holds the airlift's hose, from its middle facing right.
const ARM: Vec2 = Vec2 { x: 7.0, y: 6.0 };

/// Where the airlift blows out what it draws up: the top of the sub's stern.
const PORT: Vec2 = Vec2 { x: -8.0, y: -5.0 };

/// Grains in flight to the nozzle from a cell under its whole pull at full suction.
const GRAINS: u32 = 5;

/// Steps a grain takes from the silt to the nozzle.
const GRAIN_LIFE: u32 = 24;

/// Steps a puff of silt takes up the hose.
const HOSE_PUFF: u32 = 16;

/// Steps between two chips off a relic the airlift scours.
const CHIP_EVERY: u32 = 4;

/// A pixel of a cell's height: a cell sinks a row each seventh of it drawn off,
/// and keeps a row till it goes.
const ROWS: f32 = 7.0;

/// A puff of silt stirred up where it is worked.
pub(crate) const PLUME: Emitter = Emitter {
    count: 3,
    life: 40,
    speed: 20.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 1.4,
    gravity: -10.0,
    size: 1.0,
    color: SILT_LIGHT,
    fade: true,
};

/// A cell's silt as it goes, all at once: a cloud of murk that hangs and settles.
pub(crate) const CLOUD: Emitter = Emitter {
    count: 16,
    life: 90,
    speed: 12.0,
    spread: std::f32::consts::TAU,
    gravity: 3.0,
    size: 2.0,
    color: SILT.with_alpha(170),
    ..PLUME
};

/// What the airlift blows out of the sub's stern, rising behind it.
const DISCHARGE: Emitter = Emitter {
    count: 3,
    life: 80,
    speed: 12.0,
    angle: -2.2,
    spread: 1.3,
    gravity: -5.0,
    size: 2.0,
    color: SILT.with_alpha(140),
    fade: true,
};

/// Chips of stone off a relic the airlift scours.
const CHIPS: Emitter = Emitter {
    count: 4,
    life: 24,
    speed: 30.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: std::f32::consts::TAU,
    gravity: 60.0,
    size: 1.0,
    color: STONE_LIGHT,
    fade: true,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Silt {
    /// Its body in the physics, a fixed box over its cell.
    pub id: u32,
    pub cell: Rect,
    /// The share of it left, from 1 down; at nothing it is gone.
    pub left: f32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Airlift {
    /// From 0 to 1.
    pub suction: f32,
    /// Whether it scoured the relic on the last step.
    pub scouring: bool,
}

/// The silt of the map's `silt` places, as fixed bodies, but none in a cell the
/// relic or the sub is in at the start.
pub fn place(map: &Map, clear: &[Rect], physics: &mut Physics, ids: &mut Ids) -> Vec<Silt> {
    let mut silt = Vec::new();
    for spot in map.spawns_of("silt") {
        let cell = map.cell_rect(spot);
        if clear.iter().any(|rect| rect.overlaps(cell)) {
            continue;
        }
        let id = ids.next_id();
        let shape = Shape::Box {
            w: cell.w,
            h: cell.h,
        };
        physics.add(id, NewBody::fixed(shape, cell.center()).friction(0.8));
        silt.push(Silt {
            id,
            cell,
            left: 1.0,
        });
    }
    silt
}

/// The share of a pull that reaches a cell `distance` pixels from the cell
/// pulled on: all of it there, falling to none `bite` pixels away.
pub fn share(distance: f32, bite: f32) -> f32 {
    if distance < 1.0 {
        1.0
    } else {
        (1.0 - distance / bite).max(0.0)
    }
}

impl World {
    /// Whether a cell of silt is next to the relic, where the airlift must be gentle.
    pub fn next_to_relic(&self, cell: Rect) -> bool {
        let near = self.tuning.airlift.near * PX_PER_M;
        (self.relic_rect()).is_some_and(|relic| distance_to(cell.center(), relic) <= near + 4.0)
    }

    /// The cells of silt a pull on cell `index` reaches within `bite` meters,
    /// by their index, each with the share of the pull it feels.
    pub fn pulls(&self, index: usize, bite: f32) -> Vec<(usize, f32)> {
        let Some(at) = self.silt.get(index).map(|silt| silt.cell.center()) else {
            return Vec::new();
        };
        let bite = bite * PX_PER_M;
        (self.silt.iter().enumerate())
            .map(|(other, silt)| (other, share(silt.cell.center().distance(at), bite)))
            .filter(|&(_, share)| share > 0.0)
            .collect()
    }

    /// What the airlift pulls now, if it sucks: each cell it reaches, with the
    /// share of its suction that cell feels.
    pub fn airlift_pulls(&self) -> Vec<(usize, f32)> {
        match self.work() {
            Some(Work::Airlift(index)) if self.airlift.suction > 0.0 => {
                let suction = self.airlift.suction;
                (self.pulls(index, self.tuning.airlift.bite).into_iter())
                    .map(|(cell, share)| (cell, share * suction))
                    .collect()
            }
            _ => Vec::new(),
        }
    }

    /// Takes `amount` of a cell times its share off each cell pulled, and
    /// clears those with nothing left: their bodies go, and their silt hangs in
    /// the water as murk.
    pub(crate) fn draw_off(&mut self, pulls: &[(usize, f32)], amount: f32, events: &mut Vec<Event>) {
        for &(index, share) in pulls {
            if let Some(silt) = self.silt.get_mut(index) {
                silt.left -= amount * share;
            }
        }
        let mut index = self.silt.len();
        while index > 0 {
            index -= 1;
            if self.silt[index].left <= 0.0 {
                let silt = self.silt.remove(index);
                self.physics.remove(silt.id);
                self.bursts
                    .push(Burst::new(CLOUD, silt.cell.center(), self.tick, silt.id));
                events.push(Event::Cleared);
            }
        }
    }

    /// The airlift's part of a step: suction, the silt it clears, the air it
    /// spends, and the relic it scours.
    pub(crate) fn use_airlift(
        &mut self,
        input: &Input,
        work: Option<Work>,
        events: &mut Vec<Event>,
    ) {
        let tuning = self.tuning.airlift.clone();
        let target = match work {
            Some(Work::Airlift(index)) if input.a => Some(index),
            _ => None,
        };
        self.airlift.scouring = false;
        let Some(index) = target else {
            self.airlift.suction = (self.airlift.suction - FALL * tuning.ramp * DT).max(0.0);
            return;
        };
        self.airlift.suction = (self.airlift.suction + tuning.ramp * DT).min(1.0);
        let suction = self.airlift.suction;
        self.draw_air(suction * tuning.air * DT);

        let pulls = self.pulls(index, tuning.bite);
        // The roughest pull on silt next to the relic, above gentle.
        let rough = (pulls.iter())
            .filter(|&&(cell, _)| self.next_to_relic(self.silt[cell].cell))
            .map(|&(_, share)| suction * share)
            .filter(|&pull| pull > tuning.gentle)
            .map(|pull| (pull - tuning.gentle) / (1.0 - tuning.gentle))
            .fold(0.0, f32::max);
        let cell = self.silt[index].cell;
        if rough > 0.0 && self.relic.fate.is_none() {
            self.relic.condition = (self.relic.condition - rough * tuning.harm * DT).max(0.0);
            self.airlift.scouring = true;
            if let Some(relic) = self.relic_rect()
                && self.tick.is_multiple_of(CHIP_EVERY)
            {
                let middle = cell.center();
                let at = vec2(
                    middle.x.clamp(relic.x, relic.x + relic.w),
                    middle.y.clamp(relic.y, relic.y + relic.h),
                );
                self.bursts.push(Burst::new(CHIPS, at, self.tick, 5));
            }
        }
        if self.tick.is_multiple_of(PLUME_EVERY) {
            self.bursts
                .push(Burst::new(PLUME, nozzle(&self.silt[index]), self.tick, 3));
            if let Some(sub) = self.physics.body(self.sub.id) {
                let facing_left = self.sub.facing_left;
                let mut blow = DISCHARGE;
                if facing_left {
                    blow.angle = -std::f32::consts::PI - blow.angle;
                }
                blow.count = 1 + (suction * DISCHARGE.count as f32) as u32;
                let port = on_sub(sub.pos, facing_left, PORT);
                self.bursts.push(Burst::new(blow, port, self.tick, self.tick));
            }
        }
        self.draw_off(&pulls, suction * tuning.clear * DT, events);
    }
}

/// Rows a cell of silt has sunk by as it is drawn off.
pub fn sunk(silt: &Silt) -> i32 {
    ((1.0 - silt.left) * ROWS).floor().clamp(0.0, ROWS - 1.0) as i32
}

/// The top middle of what is left of a cell of silt, where a nozzle or a hand
/// works it.
pub fn nozzle(silt: &Silt) -> Vec2 {
    vec2(silt.cell.center().x, silt.cell.y + sunk(silt) as f32)
}

/// Whether the point is open water, for the shape of the silt round it: no
/// silt, no relic and no rock.
fn open(world: &World, point: Vec2) -> bool {
    !(world.silt.iter()).any(|silt| silt.cell.contains(point))
        && !world.relic_rect().is_some_and(|relic| relic.contains(point))
        && world
            .map
            .cell_at(point)
            .is_none_or(|cell| !world.map.is_solid(cell))
}

/// The frame of a cell of silt by what is open round it: buried under more
/// silt; a surface; a surface rounded off at its left, its right, or both.
pub fn silt_frame(world: &World, silt: &Silt) -> u32 {
    let middle = silt.cell.center();
    let step = silt.cell.w;
    if !open(world, middle - vec2(0.0, step)) {
        return 0;
    }
    let left = open(world, middle - vec2(step, 0.0)) && open(world, middle - vec2(step, step));
    let right = open(world, middle + vec2(step, 0.0)) && open(world, middle + vec2(step, -step));
    match (left, right) {
        (false, false) => 1,
        (true, false) => 2,
        (false, true) => 3,
        (true, true) => 4,
    }
}

/// The silt: each cell from its foot, a surface sinking as it is drawn off.
pub fn draw_silt(world: &World, d: &mut DrawList) {
    for silt in &world.silt {
        let frame = silt_frame(world, silt);
        let sink = if frame == 0 { 0 } else { sunk(silt) };
        d.sprite("silt", vec2(silt.cell.x, silt.cell.y + silt.cell.h))
            .frame(frame)
            .stretch(0, -sink)
            .tag("silt", silt.id);
    }
}

/// A grain's place in flight, from 0 at its start to 1 at its end, and which
/// it is, by the step and a seed.
fn flight(tick: u32, seed: u32, grain: u32, count: u32, life: u32) -> f32 {
    let age = (tick + seed * 7 + grain * life / count.max(1)) % life;
    age as f32 / life as f32
}

/// Where a grain starts on a cell's surface, by its seed.
fn grain_start(silt: &Silt, grain: u32) -> Vec2 {
    let across = ((silt.id * 5 + grain * 3) % 7) as f32 + 0.5;
    vec2(silt.cell.x + across, nozzle(silt).y + 0.5)
}

/// The airlift at work: its hose from the sub's arm to the nozzle, puffs of
/// silt going up it, and grains of silt drawn into the nozzle from every cell
/// it pulls, more the harder it pulls.
pub fn draw_airlift(world: &World, d: &mut DrawList, sub: Vec2) {
    let Some(Work::Airlift(index)) = world.work() else {
        return;
    };
    let (Some(silt), true) = (world.silt.get(index), world.airlift.suction > 0.0) else {
        return;
    };
    let mouth = nozzle(silt) - vec2(0.0, 2.0);
    let arm = on_sub(sub, world.sub.facing_left, ARM);
    let sag = vec2(0.0, (arm.distance(mouth) * 0.2).min(6.0));
    let middle = (arm + mouth) / 2.0 + sag;
    let hose = [arm, middle, mouth];
    d.stroke(&hose, 2.0, INK).tag("airlift", 0);
    d.stroke(&hose, 1.0, ROCK_LIGHT).tag("airlift", 1);
    d.rect(Rect::centered(mouth, 3.0, 2.0), HULL)
        .tag("nozzle", 0);

    let tick = world.tick;
    for (cell, pull) in world.airlift_pulls() {
        let Some(silt) = world.silt.get(cell) else {
            continue;
        };
        let count = (pull * GRAINS as f32).ceil() as u32;
        for grain in 0..count {
            let along = flight(tick, silt.id, grain, count, GRAIN_LIFE);
            let start = grain_start(silt, grain);
            // Slow off the silt, then quick into the nozzle.
            let at = start + (mouth - start) * (along * along);
            let color = if grain % 2 == 0 { SILT_LIGHT } else { SILT };
            d.rect(Rect::centered(at, 1.0, 1.0), color)
                .tag("grain", silt.id * GRAINS + grain);
        }
    }
    // Silt on its way up the hose: lumps of it, more at more suction.
    let puffs = 1 + (world.airlift.suction * 2.0) as u32;
    for puff in 0..puffs {
        let along = flight(tick, 0, puff, puffs, HOSE_PUFF);
        let at = if along < 0.5 {
            mouth + (middle - mouth) * (along * 2.0)
        } else {
            middle + (arm - middle) * (along * 2.0 - 1.0)
        };
        d.rect(Rect::centered(at, 2.0, 2.0), SILT_DARK)
            .tag("hose_silt", puff);
    }
}

/// The diver fanning: grains swirling up off every cell its hand stirs.
pub fn draw_fanning(world: &World, d: &mut DrawList) {
    let (Some(Work::Fan(index)), true) = (world.work(), world.diver.fanning) else {
        return;
    };
    let tick = world.tick;
    for (cell, share) in world.pulls(index, world.tuning.diver.fan_bite) {
        let Some(silt) = world.silt.get(cell) else {
            continue;
        };
        let count = (share * 3.0).ceil() as u32;
        for grain in 0..count {
            let along = flight(tick, silt.id, grain, count, GRAIN_LIFE);
            let start = grain_start(silt, grain);
            let swirl = if (grain + tick / 8).is_multiple_of(2) {
                1.0
            } else {
                -1.0
            };
            let at = start + vec2(swirl * along * 3.0, -along * 9.0);
            d.rect(Rect::centered(at, 1.0, 1.0), SILT_LIGHT)
                .tag("grain", silt.id * GRAINS + grain);
        }
    }
}

/// The nozzle while the airlift sucks, for its work light.
pub fn working_nozzle(world: &World) -> Option<Vec2> {
    match world.work() {
        Some(Work::Airlift(index)) if world.airlift.suction > 0.0 => {
            world.silt.get(index).map(nozzle)
        }
        _ => None,
    }
}
