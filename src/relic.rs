//! The relic: its kinds' forms, its body, and what happens to it after each
//! physics step: knocks, the strain of a tilt it cannot bear, and its fate.
//!
//! A kind's numbers are the tuning's `[relic] kinds`; its shape, attach points and
//! sprite are its entry in [`FORMS`], since they go with the art.
//!
//! A knock is a change of the relic's velocity within one physics step, which
//! only a contact makes. One above its kind's threshold costs condition.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Fate, PX_PER_M, RelicKind, World, depth_of};

/// A kind of relic's shape: its body's box in pixels, its sprite's outline
/// included, and its attach points from its middle before it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Form {
    /// Its kind's name, and its sprite's.
    pub name: &'static str,
    pub w: f32,
    pub h: f32,
    pub points: &'static [Vec2],
}

/// Every kind's form: a tablet with two points, a long column with one at each
/// end that has to be lifted level, and a small vase with one at its neck.
pub const FORMS: [Form; 3] = [
    Form {
        name: "tablet",
        w: 22.0,
        h: 12.0,
        points: &[Vec2 { x: -8.0, y: -6.0 }, Vec2 { x: 8.0, y: -6.0 }],
    },
    Form {
        name: "column",
        w: 44.0,
        h: 8.0,
        // On short strops above it, so a column hung by both is slow to tip.
        points: &[Vec2 { x: -16.0, y: -8.0 }, Vec2 { x: 16.0, y: -8.0 }],
    },
    Form {
        name: "vase",
        w: 10.0,
        h: 14.0,
        points: &[Vec2 { x: 0.0, y: -7.0 }],
    },
];

/// The form of a kind, by its name.
pub fn form(name: &str) -> Option<&'static Form> {
    FORMS.iter().find(|form| form.name == name)
}

/// Steps after a knock in which another is not counted, so one blow that takes
/// two steps to settle costs once.
pub const KNOCK_COOLDOWN: u32 = 10;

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
    /// Its body in the physics, until the crane takes it or it breaks.
    pub id: u32,
    /// Its kind's name in the tuning and in [`FORMS`].
    pub kind: String,
    /// Points of 100.
    pub condition: f32,
    /// Steps until a knock counts again.
    pub cooldown: u32,
    /// The change of its speed in the last physics step, in meters a second.
    pub jolt: f32,
    /// Whether it was tilted past what it bears on the last step.
    pub straining: bool,
    /// What became of it, once the crane has it or it broke.
    pub fate: Option<Fate>,
}

/// A relic's body, to add with its middle at `pos`, turning at `spin` and slowed
/// in its turning by `spin_drag` a second.
pub fn body(form: &Form, kind: &RelicKind, pos: Vec2, spin_drag: f32) -> NewBody {
    NewBody::dynamic(
        Shape::Box {
            w: form.w,
            h: form.h,
        },
        pos,
    )
    .density(kind.mass / (form.w * form.h))
    .friction(0.6)
    .damping(0.0, spin_drag)
}

/// A point from a body's middle, turned by `angle`.
pub fn turned(point: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = trig::sin_cos(angle);
    vec2(point.x * cos - point.y * sin, point.x * sin + point.y * cos)
}

/// How far an angle is from level, either way up, in radians from 0 to pi/2.
pub fn tilt(angle: f32) -> f32 {
    let off = angle.abs() % std::f32::consts::PI;
    off.min(std::f32::consts::PI - off)
}

/// The same with its way: positive with the right end down, from -pi/2 to pi/2.
pub fn lean(angle: f32) -> f32 {
    let off = angle.rem_euclid(std::f32::consts::PI);
    if off > std::f32::consts::FRAC_PI_2 {
        off - std::f32::consts::PI
    } else {
        off
    }
}

impl World {
    /// The relic's kind in the tuning. Panics on a kind the tuning lacks, which
    /// `scenarios::build` and the invariants rule out.
    pub fn relic_kind(&self) -> &RelicKind {
        match (self.tuning.relic.kinds.iter()).find(|kind| kind.name == self.relic.kind) {
            Some(kind) => kind,
            None => panic!(
                "the relic is a `{}`, which [relic] kinds lacks",
                self.relic.kind
            ),
        }
    }

    /// The relic's form. The tablet's for a kind with none, which the
    /// invariants rule out.
    pub fn relic_form(&self) -> &'static Form {
        form(&self.relic.kind).unwrap_or(&FORMS[0])
    }

    /// Whether the relic is in the water and nothing has it yet: not hooked,
    /// recovered or broken.
    pub fn relic_loose(&self) -> bool {
        self.relic.fate.is_none()
            && !self.crane.hooked
            && self.physics.body(self.relic.id).is_some()
    }

    /// Where attach point `index` is in the world, while the relic is in the water.
    pub fn attach_point(&self, index: usize) -> Option<Vec2> {
        let body = self.physics.body(self.relic.id)?;
        let point = *self.relic_form().points.get(index)?;
        Some(body.pos + turned(point, body.angle))
    }

    /// The box the relic covers, unturned, while it is in the water.
    pub fn relic_rect(&self) -> Option<Rect> {
        let body = self.physics.body(self.relic.id)?;
        let form = self.relic_form();
        Some(Rect::centered(body.pos, form.w, form.h))
    }

    /// Sets the relic's velocity, in pixels a second, and its spin. The physics
    /// sets only velocities, so a new spin means the body is taken out and put
    /// back as it was, turning at the new rate.
    pub(crate) fn move_relic(&mut self, vel: Vec2, spin: f32) {
        let Some(state) = self.physics.body(self.relic.id).copied() else {
            return;
        };
        if (spin - state.spin).abs() < 1e-2 {
            self.physics.set_velocity(self.relic.id, vel);
            return;
        }
        let spin_drag = self.tuning.relic.spin_drag;
        let new = body(self.relic_form(), self.relic_kind(), state.pos, spin_drag)
            .angle(state.angle)
            .velocity(vel)
            .spin(spin);
        self.physics.remove(self.relic.id);
        self.physics.add(self.relic.id, new);
    }

    /// The relic's part of a step after the physics moved it: knocks, the strain
    /// of a tilt, the crane taking it aboard, and its fate.
    pub(crate) fn settle_load(&mut self, aimed: Option<Vec2>, events: &mut Vec<Event>) {
        let (Some(aimed), Some(body)) = (aimed, self.physics.body(self.relic.id)) else {
            return;
        };
        let (pos, vel, angle) = (body.pos, body.vel, body.angle);
        self.relic.jolt = (vel - aimed).length() / PX_PER_M;
        self.relic.cooldown = self.relic.cooldown.saturating_sub(1);
        if self.relic.fate.is_some() {
            return;
        }

        let kind = self.relic_kind().clone();
        if self.relic.cooldown == 0 && self.relic.jolt > kind.fragile_above {
            self.knock(
                self.relic.jolt,
                self.relic.jolt - kind.fragile_above,
                events,
            );
        }

        self.relic.straining = kind.max_tilt.is_some_and(|most| tilt(angle) > most);
        if self.relic.straining {
            let loss = self.tuning.relic.tilt_loss * DT;
            self.relic.condition = (self.relic.condition - loss).max(0.0);
        }

        let taken = self.crane.hooked && depth_of(pos.y) <= self.tuning.crane.aboard;
        if taken && self.relic.condition > 0.0 {
            let speed = vel.length() / PX_PER_M;
            let safe_rate = self.tuning.crane.safe_rate;
            if speed > safe_rate {
                self.knock(speed, speed - safe_rate, events);
            }
        }

        let frames = self.tick;
        if self.relic.condition <= 0.0 {
            // It breaks apart, and its bags, cut loose, are lost with it.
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

    /// Takes the relic and its bags out of the physics, and off the hook.
    fn take_load(&mut self) {
        self.physics.remove(self.relic.id);
        self.take_bags();
        self.crane.hooked = false;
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
