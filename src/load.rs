//! The load: the relic, the lift bag rigged to it, and the rope between them.
//!
//! The relic weighs its wet weight. The bag lifts a kilogram for each litre it
//! holds, by the pressure model of `lift`, and a rope of a fixed length joins
//! their middles. The rope is the game's own: each step, if it is taut, it takes
//! away the speed at which the two part, shared by their masses, before the
//! physics step moves them. It pulls on the relic's middle, so the rigging never
//! turns the relic; only what it touches does.
//!
//! A knock is a change of the relic's velocity within one physics step, which
//! only a contact makes. One above the tuning's threshold costs condition.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::lift::{capacity, pressure, volume};
use crate::sub::SUB_RADIUS;
use crate::{Event, Fate, PX_PER_M, SURFACE_Y, World, depth_of};

/// The relic's body, a box, in pixels: its sprite with its outline.
pub const RELIC_W: f32 = 22.0;
pub const RELIC_H: f32 = 12.0;

/// The radius of the bag's body, a circle, in pixels: the bag when full.
pub const BAG_RADIUS: f32 = 7.0;

/// The relic's two attach points, from its middle, before it is turned.
pub const ATTACH: [Vec2; 2] = [Vec2 { x: -8.0, y: -6.0 }, Vec2 { x: 8.0, y: -6.0 }];

/// Steps after a knock in which another is not counted, so one blow that takes
/// two steps to settle costs once.
pub const KNOCK_COOLDOWN: u32 = 10;

/// Steps between two puffs of bubbles from a bag that vents or spills.
const BUBBLE_EVERY: u32 = 5;

const BUBBLES: Emitter = Emitter {
    count: 3,
    life: 50,
    speed: 14.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: 1.2,
    gravity: -30.0,
    size: 1.0,
    color: crate::colors::FOAM,
    fade: true,
};

/// The pieces of a relic that breaks.
const SHARDS: Emitter = Emitter {
    count: 14,
    life: 70,
    speed: 30.0,
    angle: -std::f32::consts::FRAC_PI_2,
    spread: std::f32::consts::TAU,
    gravity: 25.0,
    size: 2.0,
    color: crate::colors::STONE,
    fade: true,
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Relic {
    /// Its body in the physics, until the crane takes it.
    pub id: u32,
    /// Points of 100.
    pub condition: f32,
    /// Steps until a knock counts again.
    pub cooldown: u32,
    /// The change of its speed in the last physics step, in meters a second.
    pub jolt: f32,
    /// What became of it, once the crane has it or it broke.
    pub fate: Option<Fate>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bag {
    /// Its body in the physics.
    pub id: u32,
    /// Surface litres of air.
    pub air: f32,
    /// Whether it let air out on the last step, by the valve or over its rim.
    pub venting: bool,
    pub spilling: bool,
}

/// The relic's body, to add with its middle at `pos`.
pub fn relic_body(pos: Vec2, mass: f32) -> NewBody {
    NewBody::dynamic(
        Shape::Box {
            w: RELIC_W,
            h: RELIC_H,
        },
        pos,
    )
    .density(mass / (RELIC_W * RELIC_H))
    .friction(0.6)
    .damping(0.0, 2.0)
}

fn bag_body(pos: Vec2, mass: f32) -> NewBody {
    let area = std::f32::consts::PI * BAG_RADIUS * BAG_RADIUS;
    NewBody::dynamic(Shape::Circle { radius: BAG_RADIUS }, pos)
        .density(mass / area)
        .friction(0.3)
}

/// A velocity in meters a second after a step of drag.
fn dragged(vel: Vec2, linear: f32, square: f32, mass: f32) -> Vec2 {
    let rate = (linear + square * vel.length()) / mass;
    vel / (1.0 + rate * DT)
}

impl World {
    /// Where the sub has to be near to work: the bag once rigged, the relic
    /// before. None once the crane has the relic.
    pub fn work_point(&self) -> Option<Vec2> {
        let id = self.bag.as_ref().map_or(self.relic.id, |bag| bag.id);
        self.physics.body(id).map(|body| body.pos)
    }

    /// Whether the sub is near enough to rig the relic or work the bag.
    pub fn in_reach(&self) -> bool {
        let (Some(point), Some(sub)) = (self.work_point(), self.physics.body(self.sub.id)) else {
            return false;
        };
        sub.pos.distance(point) <= self.tuning.sub.reach * PX_PER_M
    }

    /// Where a bag rigged now would be, if the water above the relic is free.
    pub fn rig_point(&self) -> Option<Vec2> {
        let relic = self.physics.body(self.relic.id)?;
        let pos = relic.pos - vec2(0.0, self.tuning.bag.rope * PX_PER_M);
        let size = 2.0 * BAG_RADIUS;
        let free = !self.map.blocks(Rect::centered(pos, size, size))
            && (self.physics.body(self.sub.id))
                .is_none_or(|sub| sub.pos.distance(pos) > SUB_RADIUS + BAG_RADIUS);
        free.then_some(pos)
    }

    /// The litres the bag holds now. Zero with no bag.
    pub fn bag_volume(&self) -> f32 {
        let Some(bag) = &self.bag else {
            return 0.0;
        };
        let depth = (self.physics.body(bag.id)).map_or(0.0, |body| depth_of(body.pos.y));
        volume(bag.air, pressure(depth), self.tuning.bag.v_max)
    }

    /// The kilograms the bag lifts now: its volume and its own lift, by the share
    /// of it under water. Zero with no bag.
    pub fn lift(&self) -> f32 {
        let Some(body) = (self.bag.as_ref()).and_then(|bag| self.physics.body(bag.id)) else {
            return 0.0;
        };
        let under = ((body.pos.y + BAG_RADIUS - SURFACE_Y) / (2.0 * BAG_RADIUS)).clamp(0.0, 1.0);
        (self.bag_volume() + self.tuning.bag.base_lift) * under
    }

    /// The pixels between the relic's middle and the bag's.
    pub fn rope_length(&self) -> Option<f32> {
        let bag = self.physics.body(self.bag.as_ref()?.id)?;
        let relic = self.physics.body(self.relic.id)?;
        Some(bag.pos.distance(relic.pos))
    }

    /// The load's part of a step before the physics moves it: rigging, air in
    /// and out, weight, lift, drag and the rope. Returns the velocity it gave the
    /// relic, in pixels a second, for `settle_load` to tell a knock by.
    pub(crate) fn work_load(
        &mut self,
        input: &Input,
        pressed: &Input,
        events: &mut Vec<Event>,
    ) -> Option<Vec2> {
        let relic = self.physics.body(self.relic.id)?;
        let (relic_pos, relic_vel) = (relic.pos, relic.vel);
        let gravity = self.tuning.water.gravity;
        let in_reach = self.in_reach();

        if self.bag.is_none() {
            let rig = pressed.a && in_reach && self.relic.fate.is_none();
            if let (true, Some(pos)) = (rig, self.rig_point()) {
                let id = self.ids.next_id();
                self.physics.add(id, bag_body(pos, self.tuning.bag.mass));
                self.bag = Some(Bag {
                    id,
                    air: 0.0,
                    venting: false,
                    spilling: false,
                });
                events.push(Event::Rigged);
            }
        } else if let Some(bag) = &mut self.bag {
            let tuning = &self.tuning.bag;
            let depth = (self.physics.body(bag.id)).map_or(0.0, |body| depth_of(body.pos.y));
            let pressure = pressure(depth);
            bag.venting = false;
            if in_reach && input.b {
                bag.venting = bag.air > 0.0;
                bag.air = (bag.air - tuning.vent_rate * pressure * DT).max(0.0);
            } else if in_reach && input.a {
                // The bag's air comes out of the sub's tank.
                let taken = (tuning.fill_rate * pressure * DT).min(self.dive.air);
                self.dive.air -= taken;
                bag.air += taken;
            }
            let most = capacity(pressure, tuning.v_max);
            bag.spilling = bag.air > most;
            bag.air = bag.air.min(most);
        }

        // Weight and drag on the relic, in meters a second.
        let tuning = &self.tuning.relic;
        let mut relic_v = relic_vel / PX_PER_M;
        relic_v.y += tuning.wet_weight * gravity / tuning.mass * DT;
        relic_v = dragged(relic_v, tuning.drag_linear, tuning.drag_square, tuning.mass);

        if let Some(bag) = &self.bag
            && let Some(body) = self.physics.body(bag.id)
        {
            let (bag_id, bag_pos, bag_vel) = (bag.id, body.pos, body.vel);
            if (bag.venting || bag.spilling) && self.tick.is_multiple_of(BUBBLE_EVERY) {
                let rim = bag_pos + vec2(0.0, BAG_RADIUS);
                self.bursts.push(Burst::new(BUBBLES, rim, self.tick, 0));
            }

            // Lift and drag on the bag.
            let tuning = &self.tuning.bag;
            let mut bag_v = bag_vel / PX_PER_M;
            bag_v.y -= self.lift() * gravity / tuning.mass * DT;
            bag_v = dragged(bag_v, tuning.drag_linear, tuning.drag_square, tuning.mass);

            // The rope: taut, it takes away the speed at which the two part, and
            // a part of its stretch.
            let rope = tuning.rope * PX_PER_M;
            let apart = bag_pos - relic_pos;
            let length = apart.length();
            if length >= rope && length > 0.0 {
                let along = apart / length;
                let parting = (bag_v - relic_v).dot(along);
                let wanted = -0.1 * (length - rope) / PX_PER_M / DT;
                if parting > wanted {
                    let relic_mass = self.tuning.relic.mass;
                    let impulse = (parting - wanted) / (1.0 / tuning.mass + 1.0 / relic_mass);
                    bag_v -= along * (impulse / tuning.mass);
                    relic_v += along * (impulse / relic_mass);
                }
            }
            self.physics.set_velocity(bag_id, bag_v * PX_PER_M);
        }

        let aimed = relic_v * PX_PER_M;
        self.physics.set_velocity(self.relic.id, aimed);
        Some(aimed)
    }

    /// The load's part of a step after the physics moved it: knocks, and the
    /// crane.
    pub(crate) fn settle_load(&mut self, aimed: Option<Vec2>, events: &mut Vec<Event>) {
        let (Some(aimed), Some(body)) = (aimed, self.physics.body(self.relic.id)) else {
            return;
        };
        let (pos, vel) = (body.pos, body.vel);
        self.relic.jolt = (vel - aimed).length() / PX_PER_M;
        self.relic.cooldown = self.relic.cooldown.saturating_sub(1);
        if self.relic.fate.is_some() {
            return;
        }

        let fragile_above = self.tuning.relic.fragile_above;
        if self.relic.cooldown == 0 && self.relic.jolt > fragile_above {
            self.knock(self.relic.jolt, self.relic.jolt - fragile_above, events);
        }

        let taken = depth_of(pos.y) <= self.tuning.crane.reach;
        if taken && self.relic.condition > 0.0 {
            let speed = vel.length() / PX_PER_M;
            let safe_rate = self.tuning.crane.safe_rate;
            if speed > safe_rate {
                self.knock(speed, speed - safe_rate, events);
            }
        }

        let frames = self.tick;
        if self.relic.condition <= 0.0 {
            // It breaks apart, and the bag, cut loose, is lost with it.
            self.bursts.push(Burst::new(SHARDS, pos, self.tick, 1));
            self.take_load();
            self.relic.fate = Some(Fate::Destroyed { frames });
            events.push(Event::Destroyed { frames });
        } else if taken {
            let condition = self.relic.condition;
            self.take_load();
            self.relic.fate = Some(Fate::Recovered { condition, frames });
            events.push(Event::Recovered { condition, frames });
        }
    }

    /// Takes the relic and its bag out of the physics.
    fn take_load(&mut self) {
        self.physics.remove(self.relic.id);
        if let Some(bag) = self.bag.take() {
            self.physics.remove(bag.id);
        }
    }

    /// Takes condition for a knock of `speed` meters a second, `over` of them
    /// above what the relic bears.
    fn knock(&mut self, speed: f32, over: f32, events: &mut Vec<Event>) {
        let loss = (over * self.tuning.relic.loss_per_mps).min(self.relic.condition);
        self.relic.condition -= loss;
        self.relic.cooldown = KNOCK_COOLDOWN;
        events.push(Event::Knocked { speed, loss });
    }
}
