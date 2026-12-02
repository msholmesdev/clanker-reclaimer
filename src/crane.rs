//! The crane on the barge: its hook hangs on a cable only so deep, so the bags
//! have to bring the relic up to it. Hooked, the crane takes the bags' place:
//! they come back aboard the sub, and the crane winches the relic up at a
//! steady rate and swings it aboard. A deep lift is two stages, bags then crane.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dive::y_of;
use crate::{Event, PX_PER_M, World};

/// Seconds the winch takes to come up to speed, so it takes up the cable gently.
const WINCH_RAMP: f32 = 2.0;

/// The pulley at the end of the crane's jib, which the cable hangs from.
pub const PULLEY: Vec2 = Vec2 { x: 124.0, y: 10.0 };

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Crane {
    /// Whether the cable has the relic.
    pub hooked: bool,
    /// Pixels of cable from the pulley to the relic's middle, once hooked.
    pub cable: f32,
    /// Meters a second the winch hauls in now: up to the tuning's `winch`.
    pub speed: f32,
}

impl World {
    /// Where the hook is: hanging at the cable's depth under the pulley, or on
    /// the relic once hooked. None once the relic is out of the water.
    pub fn hook_point(&self) -> Option<Vec2> {
        if self.crane.hooked {
            return self.physics.body(self.relic.id).map(|body| body.pos);
        }
        let in_water = self.relic.fate.is_none() && self.physics.body(self.relic.id).is_some();
        in_water.then(|| vec2(PULLEY.x, y_of(self.hook_depth())))
    }

    /// Meters: how deep the hook hangs at this site, the map's or the tuning's.
    pub fn hook_depth(&self) -> f32 {
        self.hook_depth.unwrap_or(self.tuning.crane.cable)
    }

    /// Whether the loose relic's middle is near enough the hook to hook it.
    pub fn hook_in_reach(&self) -> bool {
        let (Some(hook), Some(relic)) = (self.hook_point(), self.physics.body(self.relic.id))
        else {
            return false;
        };
        self.relic_loose() && relic.pos.distance(hook) <= self.tuning.crane.hook_reach * PX_PER_M
    }

    /// Hooks the relic: the cable takes it as it hangs, and the bags come aboard.
    pub(crate) fn hook(&mut self, events: &mut Vec<Event>) {
        let Some(relic) = self.physics.body(self.relic.id) else {
            return;
        };
        self.crane.cable = PULLEY.distance(relic.pos);
        self.crane.speed = 0.0;
        self.crane.hooked = true;
        self.take_bags();
        events.push(Event::Hooked);
    }

    /// Shortens the cable by a step of the winch, which comes up to speed.
    pub(crate) fn winch(&mut self) {
        let winch = self.tuning.crane.winch;
        self.crane.speed = (self.crane.speed + winch / WINCH_RAMP * DT).min(winch);
        self.crane.cable = (self.crane.cable - self.crane.speed * PX_PER_M * DT).max(0.0);
    }
}
