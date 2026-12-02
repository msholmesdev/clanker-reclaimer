//! Silt and the airlift that clears it. Silt lies in cells of the map's `silt`
//! places, each a fixed body until it is cleared, and it covers what is buried:
//! a bag cannot be rigged to an attach point under it.
//!
//! Held, `a` builds the airlift's suction from none to full; let go, it falls
//! away fast. A cell clears at a rate by the suction, and the airlift spends
//! air by it. Silt next to the relic has to be cleared gently: suction above
//! `gentle` there scours the relic and costs condition. So near a relic the
//! player pulses the airlift, and away from it holds it.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::load::{Work, distance_to};
use crate::{Event, PX_PER_M, World};

/// Steps between two puffs of the silt the airlift draws up.
pub(crate) const PLUME_EVERY: u32 = 6;

/// How much faster suction falls away than it builds.
const FALL: f32 = 3.0;

pub(crate) const PLUME: Emitter = Emitter {
    count: 3,
    life: 40,
    speed: 20.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 1.4,
    gravity: -10.0,
    size: 1.0,
    color: crate::colors::SILT_LIGHT,
    fade: true,
};

/// A cell's silt as it goes, all at once.
pub(crate) const CLOUD: Emitter = Emitter {
    count: 10,
    life: 50,
    speed: 16.0,
    spread: std::f32::consts::TAU,
    gravity: 6.0,
    color: crate::colors::SILT,
    ..PLUME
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

impl World {
    /// Whether a cell of silt is next to the relic, where the airlift must be gentle.
    pub fn next_to_relic(&self, cell: Rect) -> bool {
        let near = self.tuning.airlift.near * PX_PER_M;
        (self.relic_rect()).is_some_and(|relic| distance_to(cell.center(), relic) <= near + 4.0)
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

        let cell = self.silt[index].cell;
        if self.next_to_relic(cell) && suction > tuning.gentle && self.relic.fate.is_none() {
            let rough = (suction - tuning.gentle) / (1.0 - tuning.gentle);
            let loss = rough * tuning.harm * DT;
            self.relic.condition = (self.relic.condition - loss).max(0.0);
            self.airlift.scouring = true;
        }
        if self.tick.is_multiple_of(PLUME_EVERY) {
            self.bursts
                .push(Burst::new(PLUME, cell.center(), self.tick, 3));
        }
        let silt = &mut self.silt[index];
        silt.left -= suction * tuning.clear * DT;
        if silt.left <= 0.0 {
            let silt = self.silt.remove(index);
            self.physics.remove(silt.id);
            self.bursts
                .push(Burst::new(CLOUD, cell.center(), self.tick, 4));
            events.push(Event::Cleared);
        }
    }
}
