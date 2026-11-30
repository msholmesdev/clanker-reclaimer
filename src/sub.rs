//! The sub: a round pod the player flies with the arrows. It has momentum and
//! drag, never an instant stop, and neither sinks nor floats while under water.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{PX_PER_M, SURFACE_Y, World};

/// The radius of the sub's body, a circle, in pixels.
pub const SUB_RADIUS: f32 = 7.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sub {
    /// Its body in the physics.
    pub id: u32,
    /// The way it last thrust sideways, which its lamp points.
    pub facing_left: bool,
}

/// The sub's body, to add at `pos`.
pub fn body(pos: Vec2, mass: f32) -> NewBody {
    let area = std::f32::consts::PI * SUB_RADIUS * SUB_RADIUS;
    NewBody::dynamic(Shape::Circle { radius: SUB_RADIUS }, pos)
        .density(mass / area)
        .friction(0.2)
}

impl World {
    /// Thrust and drag for one step, as the sub's new velocity.
    pub(crate) fn drive_sub(&mut self, input: &Input) {
        let Some(body) = self.physics.body(self.sub.id) else {
            return;
        };
        let tuning = &self.tuning.sub;
        let mut way = vec2(input.axis_x(), input.axis_y());
        if way.x != 0.0 && way.y != 0.0 {
            way *= std::f32::consts::FRAC_1_SQRT_2;
        }
        if way.x != 0.0 {
            self.sub.facing_left = way.x < 0.0;
        }

        // The share of the sub above the surface: it weighs that much, and its
        // propeller pushes it up that much less.
        let top = body.pos.y - SUB_RADIUS;
        let out = ((SURFACE_Y - top) / (2.0 * SUB_RADIUS)).clamp(0.0, 1.0);
        let mut push = way * tuning.thrust;
        if push.y < 0.0 {
            push.y *= 1.0 - out;
        }
        push.y += self.tuning.water.gravity * out;

        let mut vel = body.vel / PX_PER_M + push * DT;
        vel = vel / (1.0 + tuning.drag * DT);
        self.physics.set_velocity(self.sub.id, vel * PX_PER_M);
    }
}
