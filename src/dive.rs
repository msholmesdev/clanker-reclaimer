//! The dive: the sub's three dials, air, hull and cargo, the barge it docks at,
//! and how a dive ends, with the payoff it shows.
//!
//! Air is surface litres in the sub's tank. The crew breathes it, the motor
//! spends more while it thrusts, and every litre put in the lift bag comes out
//! of it. The hull is points of 100; deeper than its rating it strains and loses
//! them, more the deeper it goes. Cargo is slots of small salvage.
//!
//! A dive ends four ways. `start` at the barge surfaces, the sub under it with
//! its pilot aboard, or with no sub the diver at its ladder: the cargo is sold
//! and the relic, if the crane has it, with it. With the sub's tank or the
//! diver's empty, the hull gone or the diver strained past bearing, the sub
//! and the diver are hauled up and the cargo is lost; a relic already on the
//! barge is kept. Either way the payoff shows what the dive earned, and the bank, which
//! outlives the dive, grows by it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{Event, Fate, PX_PER_M, SURFACE_Y, World, depth_of};

/// The barge at the surface, in pixels: the sub docks under it.
pub const BARGE: Rect = Rect::new(36.0, SURFACE_Y - 5.0, 76.0, 9.0);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dive {
    /// Surface litres of air in the tank.
    pub air: f32,
    /// Points of 100.
    pub hull: f32,
    /// What the sub carries, in the order it was taken.
    pub cargo: Vec<Find>,
}

/// A piece of small salvage in the sub's hold.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Find {
    /// Its kind, which is also its sprite.
    pub kind: String,
    /// Meters: where it was found.
    pub depth: f32,
    pub value: u32,
}

/// What outlives a dive: `start` keeps it when it dives again.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Career {
    /// Dives ended.
    pub dives: u32,
    /// Everything earned.
    pub bank: u32,
}

/// How a dive ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ending {
    Surfaced,
    OutOfAir,
    HullBreached,
    /// The diver strained too deep for too long.
    Blackout,
}

/// The end of a dive and what it earned: the screen after it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Payoff {
    pub ending: Ending,
    /// The step it ended on.
    pub frames: u32,
    /// The relic, then each find in the hold.
    pub lines: Vec<Line>,
    /// What it earned: the lines that were kept.
    pub total: u32,
    /// The bank with the total in it.
    pub bank: u32,
    /// The shares of the tank and the hull left, from 0 to 1.
    pub air: f32,
    pub hull: f32,
}

/// One line of the payoff.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Line {
    /// Upper case, as it is shown.
    pub name: String,
    /// The condition or the depth, as it is shown.
    pub detail: String,
    pub value: u32,
    /// Whether it counts toward the total: false for cargo lost with the sub,
    /// and for a relic that never reached the barge.
    pub kept: bool,
}

impl Dive {
    pub fn new(tank: f32) -> Self {
        Dive {
            air: tank,
            hull: 100.0,
            cargo: Vec::new(),
        }
    }
}

impl World {
    /// The sub's depth in meters.
    pub fn sub_depth(&self) -> f32 {
        (self.physics.body(self.sub.id)).map_or(0.0, |body| depth_of(body.pos.y))
    }

    /// Whether `start` ends the dive now: the sub at the surface under the
    /// barge with its pilot aboard, or with no sub, the diver at its ladder.
    pub fn docked(&self) -> bool {
        if !self.has_sub() {
            return self.at_ladder();
        }
        if self.diver_out() {
            return false;
        }
        let Some(sub) = self.physics.body(self.sub.id) else {
            return false;
        };
        let under = (BARGE.x..=BARGE.right()).contains(&sub.pos.x);
        under && depth_of(sub.pos.y) <= self.tuning.dive.dock_depth
    }

    /// The share of the air left that matters most: the sub's tank, or with no
    /// sub, the diver's.
    pub fn air_share(&self) -> f32 {
        if self.has_sub() {
            self.dive.air / self.tuning.dive.tank
        } else {
            self.diver.air / self.tuning.diver.tank
        }
    }

    /// Whether the sub's tank is low enough to read as a warning.
    pub fn air_low(&self) -> bool {
        self.dive.air < self.tuning.dive.low_air * self.tuning.dive.tank
    }

    /// Whether the sub is deeper than its hull's rating.
    pub fn straining(&self) -> bool {
        self.sub_depth() > self.tuning.dive.rating
    }

    /// Takes `litres` from the tank, or what is left. Returns what it took.
    pub(crate) fn draw_air(&mut self, litres: f32) -> f32 {
        let taken = litres.min(self.dive.air).max(0.0);
        self.dive.air -= taken;
        taken
    }

    /// The dive's part of a step, after the physics: breath, the motor, the
    /// strain on the hull, the diver's breath and strain, and the end of the
    /// dive if it has come.
    pub(crate) fn spend(&mut self, input: &Input, pressed: &Input, events: &mut Vec<Event>) {
        let tuning = self.tuning.dive.clone();
        if self.has_sub() && !self.diver_out() {
            // The pilot breathes the sub's tank while aboard, and drives it.
            let thrusting = input.axis_x() != 0.0 || input.axis_y() != 0.0;
            let motor = if thrusting { tuning.motor } else { 0.0 };
            self.draw_air((tuning.breathe + motor) * DT);
        }
        self.breathe_diver();

        let over = self.sub_depth() - tuning.rating;
        if over > 0.0 {
            self.dive.hull = (self.dive.hull - over * tuning.strain * DT).max(0.0);
        }

        let diver_out = self.diver_out();
        if self.dive.hull <= 0.0 {
            self.end(Ending::HullBreached, events);
        } else if self.dive.air <= 0.0 || (diver_out && self.diver.air <= 0.0) {
            self.end(Ending::OutOfAir, events);
        } else if diver_out && self.diver.health <= 0.0 {
            self.end(Ending::Blackout, events);
        } else if pressed.start && self.docked() {
            self.end(Ending::Surfaced, events);
        }
    }

    /// Ends the dive: works out the payoff and banks it.
    pub(crate) fn end(&mut self, ending: Ending, events: &mut Vec<Event>) {
        let frames = self.tick;
        let surfaced = ending == Ending::Surfaced;
        let mut lines = Vec::new();
        let worth = self.relic_kind().value as f32;
        let name = self.relic.kind.to_uppercase();
        lines.push(match self.relic.fate {
            Some(Fate::Recovered { condition, .. }) => Line {
                name: name.clone(),
                detail: format!("{condition:.0}%"),
                value: (worth * condition / 100.0).round() as u32,
                kept: true,
            },
            Some(Fate::Destroyed { .. }) => Line {
                name: name.clone(),
                detail: "BROKEN".into(),
                value: 0,
                kept: false,
            },
            None => Line {
                name: name.clone(),
                detail: "LEFT".into(),
                value: 0,
                kept: false,
            },
        });
        for find in &self.dive.cargo {
            lines.push(Line {
                name: find.kind.to_uppercase(),
                detail: format!("{:.0} m", find.depth),
                value: find.value,
                kept: surfaced,
            });
        }
        let total = (lines.iter().filter(|line| line.kept))
            .map(|line| line.value)
            .sum();
        self.career.dives += 1;
        self.career.bank += total;
        self.payoff = Some(Payoff {
            ending,
            frames,
            lines,
            total,
            bank: self.career.bank,
            air: self.air_share(),
            hull: self.dive.hull / 100.0,
        });
        events.push(match ending {
            Ending::Surfaced => Event::Surfaced { total, frames },
            Ending::OutOfAir => Event::OutOfAir { frames },
            Ending::HullBreached => Event::HullBreached { frames },
            Ending::Blackout => Event::Blackout { frames },
        });
    }

    /// A new dive, from the next seed, with the career kept.
    pub(crate) fn dive_again(&mut self) {
        let career = self.career.clone();
        *self = World::new(self.seed.wrapping_add(1), self.tuning.clone());
        self.career = career;
        // The controls' panel opens on its own only at the first dive.
        self.help = false;
    }
}

/// The y in pixels of a depth in meters.
pub fn y_of(depth: f32) -> f32 {
    SURFACE_Y + depth * PX_PER_M
}
