//! The diver: the player out of a vessel, in a suit with a tank, a small round
//! body that swims quicker to start and stop than the sub and slower at the top.
//!
//! The diver breathes its own tank, in surface litres like the rest, at
//! `breathe` times the pressure at its depth, so a tank goes twice as fast at
//! 10 m as at the surface. Deeper than `limit` it strains and loses points of
//! 100, as the hull does past its rating. Either run out and the dive ends.
//!
//! With no sub, the diver works from the boat: it goes in at the ladder, its
//! tank fills there, and `start` there climbs aboard and ends the dive. With a
//! sub, the diver locks out of it: `start` with the sub still and away from the
//! boat floods the lockout, which costs the sub's tank `chamber` litres times
//! the pressure, and `start` with the diver at the hatch locks it back in, its
//! tank filled from the sub's. Either way the diver fills a bag only within
//! `hose` of the boat's hose reel, and fans silt by hand, slowly, never
//! scouring the relic.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::airlift::{CLOUD, PLUME, PLUME_EVERY};
use crate::lift::pressure;
use crate::load::Work;
use crate::sub::SUB_RADIUS;
use crate::{Event, PX_PER_M, SURFACE_Y, World, depth_of};

/// The radius of the diver's body, a circle, in pixels.
pub const DIVER_RADIUS: f32 = 3.0;

/// The outlet of the compressor's hose reel on the boat's deck, in pixels: the
/// middle of the `boat` sprite's reel.
pub const REEL: Vec2 = Vec2 { x: 86.0, y: 23.0 };

/// The boat's dive ladder where it meets the water, in pixels: the middle of
/// the `boat` sprite's ladder.
pub const LADDER: Vec2 = Vec2 {
    x: 46.5,
    y: SURFACE_Y,
};

/// Pixels to either side of the ladder within which the diver is at it.
pub const LADDER_REACH: f32 = 8.0;

/// Pixels between the diver and the sub's hull within which it locks back in.
pub const HATCH: f32 = 5.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Diver {
    /// Its body in the physics, while it is in the water.
    pub id: u32,
    /// The way it last swam sideways.
    pub facing_left: bool,
    /// Surface litres of air in its tank.
    pub air: f32,
    /// Points of 100: what more strain it can take.
    pub health: f32,
    /// Whether it fanned silt on the last step.
    pub fanning: bool,
}

impl Diver {
    /// A diver with its id and a full tank, not yet in the water.
    pub fn new(id: u32, tank: f32) -> Self {
        Diver {
            id,
            facing_left: false,
            air: tank,
            health: 100.0,
            fanning: false,
        }
    }
}

/// The diver's body, to add at `pos`.
pub fn body(pos: Vec2, mass: f32) -> NewBody {
    let area = std::f32::consts::PI * DIVER_RADIUS * DIVER_RADIUS;
    NewBody::dynamic(
        Shape::Circle {
            radius: DIVER_RADIUS,
        },
        pos,
    )
    .density(mass / area)
    .friction(0.2)
}

impl World {
    /// Whether the diver is in the water.
    pub fn diver_out(&self) -> bool {
        self.physics.body(self.diver.id).is_some()
    }

    /// Whether there is a sub: none in a site worked from the boat.
    pub fn has_sub(&self) -> bool {
        self.physics.body(self.sub.id).is_some()
    }

    /// Where the one the arrows move is, and its radius: the diver while it is
    /// out, else the sub.
    pub fn player(&self) -> Option<(Vec2, f32)> {
        if let Some(diver) = self.physics.body(self.diver.id) {
            return Some((diver.pos, DIVER_RADIUS));
        }
        (self.physics.body(self.sub.id)).map(|sub| (sub.pos, SUB_RADIUS))
    }

    /// The depth of the one the arrows move, in meters.
    pub fn player_depth(&self) -> f32 {
        self.player().map_or(0.0, |(pos, _)| depth_of(pos.y))
    }

    /// The diver's depth in meters, while it is out.
    pub fn diver_depth(&self) -> Option<f32> {
        (self.physics.body(self.diver.id)).map(|body| depth_of(body.pos.y))
    }

    /// Whether the diver is deeper than its limit.
    pub fn diver_straining(&self) -> bool {
        self.diver_depth()
            .is_some_and(|depth| depth > self.tuning.diver.limit)
    }

    /// Whether the diver's tank is low enough to read as a warning.
    pub fn diver_air_low(&self) -> bool {
        self.diver_out() && self.diver.air < self.tuning.dive.low_air * self.tuning.diver.tank
    }

    /// Whether the diver is at the boat's ladder: at the surface, beside it.
    pub fn at_ladder(&self) -> bool {
        let Some(diver) = self.physics.body(self.diver.id) else {
            return false;
        };
        let beside = (diver.pos.x - LADDER.x).abs() <= LADDER_REACH;
        beside && depth_of(diver.pos.y) <= self.tuning.dive.dock_depth
    }

    /// Whether the diver is near enough the boat's reel for its hose to reach.
    pub fn in_hose_reach(&self) -> bool {
        (self.physics.body(self.diver.id))
            .is_some_and(|diver| diver.pos.distance(REEL) <= self.tuning.diver.hose * PX_PER_M)
    }

    /// The bags there are to rig: the sub's, or with no sub, the diver's.
    pub fn bag_count(&self) -> u32 {
        if self.has_sub() {
            self.tuning.bag.count
        } else {
            self.tuning.diver.bags
        }
    }

    /// The sub's tank litres flooding the lockout costs now.
    pub fn lockout_cost(&self) -> f32 {
        self.tuning.diver.chamber * pressure(self.sub_depth().max(0.0))
    }

    /// Where the diver would come out of the sub now: under it, behind it or
    /// over it, the first in open water. None if none is.
    fn hatch_spot(&self) -> Option<Vec2> {
        let sub = self.physics.body(self.sub.id)?;
        let apart = SUB_RADIUS + DIVER_RADIUS + 1.0;
        let behind = if self.sub.facing_left { 1.0 } else { -1.0 };
        let size = 2.0 * DIVER_RADIUS + 2.0;
        [
            vec2(0.0, apart),
            vec2(behind * apart, 0.0),
            vec2(0.0, -apart),
        ]
        .into_iter()
        .map(|offset| sub.pos + offset)
        .find(|&spot| {
            let rect = Rect::centered(spot, size, size);
            !self.map.blocks(rect)
                && !self.silt.iter().any(|silt| silt.cell.overlaps(rect))
                && depth_of(spot.y) > 0.0
        })
    }

    /// Whether `start` now would lock the diver out of the sub.
    pub fn can_lock_out(&self) -> bool {
        let Some(sub) = self.physics.body(self.sub.id) else {
            return false;
        };
        !self.diver_out()
            && !self.docked()
            && sub.vel.length() < self.tuning.diver.still * PX_PER_M
            && self.dive.air > self.lockout_cost()
            && self.hatch_spot().is_some()
    }

    /// Whether `start` now would lock the diver back into the sub.
    pub fn can_lock_in(&self) -> bool {
        let (Some(diver), Some(sub)) = (
            self.physics.body(self.diver.id),
            self.physics.body(self.sub.id),
        ) else {
            return false;
        };
        diver.pos.distance(sub.pos) <= SUB_RADIUS + DIVER_RADIUS + HATCH
    }

    /// The lockout on a press of `start`: out of the sub or back in. Returns
    /// whether it took the press.
    pub(crate) fn lock(&mut self, pressed: &Input, events: &mut Vec<Event>) -> bool {
        if !pressed.start {
            return false;
        }
        if self.can_lock_in() {
            self.physics.remove(self.diver.id);
            let wanted = self.tuning.diver.tank - self.diver.air;
            self.diver.air += self.draw_air(wanted);
            self.diver.health = 100.0;
            self.diver.fanning = false;
            events.push(Event::LockedIn);
            return true;
        }
        if self.can_lock_out() {
            let Some(spot) = self.hatch_spot() else {
                return false;
            };
            self.draw_air(self.lockout_cost());
            let mass = self.tuning.diver.mass;
            self.physics.add(self.diver.id, body(spot, mass));
            self.diver.facing_left = self.sub.facing_left;
            events.push(Event::LockedOut);
            return true;
        }
        false
    }

    /// Kicks and drag for one step, as the diver's new velocity. At the surface
    /// it floats, as the sub does.
    pub(crate) fn drive_diver(&mut self, input: &Input) {
        let Some(body) = self.physics.body(self.diver.id) else {
            return;
        };
        let tuning = &self.tuning.diver;
        let mut way = vec2(input.axis_x(), input.axis_y());
        if way.x != 0.0 && way.y != 0.0 {
            way *= std::f32::consts::FRAC_1_SQRT_2;
        }
        if way.x != 0.0 {
            self.diver.facing_left = way.x < 0.0;
        }
        let top = body.pos.y - DIVER_RADIUS;
        let out = ((SURFACE_Y - top) / (2.0 * DIVER_RADIUS)).clamp(0.0, 1.0);
        let mut push = way * tuning.thrust;
        if push.y < 0.0 {
            push.y *= 1.0 - out;
        }
        push.y += self.tuning.water.gravity * out;

        let mut vel = body.vel / PX_PER_M + push * DT;
        vel = vel / (1.0 + tuning.drag * DT);
        self.physics.set_velocity(self.diver.id, vel * PX_PER_M);
    }

    /// Fans the silt `work` names by hand while `a` is held: slow, and it costs
    /// the diver's breath, but it never scours the relic.
    pub(crate) fn fan(&mut self, input: &Input, work: Option<Work>, events: &mut Vec<Event>) {
        self.diver.fanning = false;
        let Some(Work::Fan(index)) = work else {
            return;
        };
        if !input.a || index >= self.silt.len() {
            return;
        }
        self.diver.fanning = true;
        let cell = self.silt[index].cell;
        if self.tick.is_multiple_of(PLUME_EVERY) {
            self.bursts
                .push(Burst::new(PLUME, cell.center(), self.tick, 3));
        }
        let silt = &mut self.silt[index];
        silt.left -= self.tuning.diver.fan * DT;
        if silt.left <= 0.0 {
            let silt = self.silt.remove(index);
            self.physics.remove(silt.id);
            self.bursts
                .push(Burst::new(CLOUD, cell.center(), self.tick, 4));
            events.push(Event::Cleared);
        }
    }

    /// The diver's part of a step, after the physics: its breath, more while it
    /// fans, its strain past its limit, and its tank filling at the ladder.
    pub(crate) fn breathe_diver(&mut self) {
        let Some(depth) = self.diver_depth() else {
            return;
        };
        let tuning = &self.tuning.diver;
        if self.at_ladder() {
            self.diver.air = (self.diver.air + tuning.refill * DT).min(tuning.tank);
            self.diver.health = 100.0;
            return;
        }
        let fanning = if self.diver.fanning {
            tuning.fan_air
        } else {
            0.0
        };
        let breath = (tuning.breathe + fanning) * pressure(depth.max(0.0)) * DT;
        self.diver.air = (self.diver.air - breath).max(0.0);
        let over = depth - tuning.limit;
        if over > 0.0 {
            self.diver.health = (self.diver.health - over * tuning.strain * DT).max(0.0);
        }
    }
}
