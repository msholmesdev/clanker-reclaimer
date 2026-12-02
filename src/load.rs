//! The load: the lift bags rigged to the relic's attach points, the ropes
//! between them, the crane's cable once it is hooked, and what the sub's `a` and
//! `b` do to them.
//!
//! The relic weighs its wet weight at its middle. Each bag lifts a kilogram for
//! each litre it holds, by the pressure model of `lift`, and a rope of a fixed
//! length joins it to its attach point. The ropes are the game's own: each step,
//! a taut rope takes away the speed at which its two ends part, shared by the
//! bag's mass and the relic's mass and turning, so a bag pulls the relic's point
//! toward it and an uneven pull tilts it. The crane's cable is a rope to the
//! relic's middle from a point that does not move, and it shortens as it winches.
//!
//! A bag that breaks the surface tips over and loses its air.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::crane::PULLEY;
use crate::lift::{capacity, pressure, volume};
use crate::sub::SUB_RADIUS;
use crate::{Event, PX_PER_M, SURFACE_Y, World, depth_of};

/// The radius of a bag's body, a circle, in pixels: the bag when full.
pub const BAG_RADIUS: f32 = 7.0;

/// Steps between two puffs of bubbles from a bag that vents or spills.
const BUBBLE_EVERY: u32 = 5;

/// Pixels between the sub and silt within which the airlift comes before all
/// else `a` might work: silt the sub all but touches is what it means to dig.
const DIGGING: f32 = 6.0;

/// Passes over the ropes a step, so two ropes on one relic agree.
const PASSES: usize = 4;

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

/// The air of a bag that broaches, all at once.
const GUSH: Emitter = Emitter {
    count: 16,
    life: 40,
    speed: 30.0,
    ..BUBBLES
};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bag {
    /// Its body in the physics.
    pub id: u32,
    /// The relic's attach point it is rigged to.
    pub point: usize,
    /// Surface litres of air.
    pub air: f32,
    /// Whether it took air from the sub on the last step.
    pub filling: bool,
    /// Whether it let air out on the last step, by the valve or over its rim.
    pub venting: bool,
    pub spilling: bool,
}

/// What the sub's `a` works on now: whichever of these is nearest it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Work {
    /// Rig a bag to this attach point, on a press.
    Rig(usize),
    /// Air into this bag, by its index in `bags`, while held; `b` vents it.
    Bag(usize),
    /// Hook the crane to the relic, on a press.
    Hook,
    /// Clear this cell of silt, by its index in `silt`, while held.
    Airlift(usize),
    /// Fan this cell of silt away by hand, by its index in `silt`, while held:
    /// the diver's.
    Fan(usize),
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

/// The distance from a point to a rect, 0 inside it.
pub fn distance_to(point: Vec2, rect: Rect) -> f32 {
    let nearest = vec2(
        point.x.clamp(rect.x, rect.right()),
        point.y.clamp(rect.y, rect.bottom()),
    );
    point.distance(nearest)
}

/// A body the ropes pull on, in meters and meters a second.
struct End {
    pos: Vec2,
    vel: Vec2,
    /// One over its mass; 0 for the crane, which does not give.
    inv_mass: f32,
}

/// The relic, which turns as well, in meters and radians.
struct Load {
    pos: Vec2,
    vel: Vec2,
    spin: f32,
    inv_mass: f32,
    inv_inertia: f32,
}

/// One rope of `length` meters from `point`, the relic's attach point from its
/// middle, turned, to `end`. If it is taut it takes away the speed at which its
/// ends part, and a share of its stretch.
fn tie(load: &mut Load, point: Vec2, end: &mut End, length: f32) {
    let apart = end.pos - (load.pos + point);
    let stretched = apart.length();
    if stretched < length || stretched <= 0.0 {
        return;
    }
    let along = apart / stretched;
    let point_vel = load.vel + vec2(-load.spin * point.y, load.spin * point.x);
    let parting = (end.vel - point_vel).dot(along);
    let wanted = -0.1 * (stretched - length) / DT;
    if parting <= wanted {
        return;
    }
    let arm = point.x * along.y - point.y * along.x;
    let give = end.inv_mass + load.inv_mass + arm * arm * load.inv_inertia;
    let impulse = (parting - wanted) / give;
    end.vel -= along * (impulse * end.inv_mass);
    load.vel += along * (impulse * load.inv_mass);
    load.spin += arm * impulse * load.inv_inertia;
}

impl World {
    /// What `a` works on now, for the diver while it is out, else the sub: silt
    /// it all but touches, or else the nearest of a bag within its reach, an
    /// attach point a bag can be rigged to, the crane's hook, and silt within
    /// the airlift's reach, or the diver's.
    pub fn work(&self) -> Option<Work> {
        let (sub, radius) = self.player()?;
        let diver = self.diver_out();
        let dig = |index| {
            if diver {
                Work::Fan(index)
            } else {
                Work::Airlift(index)
            }
        };
        let touching = (self.silt.iter().enumerate())
            .map(|(index, silt)| (index, distance_to(sub, silt.cell)))
            .filter(|&(_, distance)| distance <= radius + DIGGING)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((index, _)) = touching {
            return Some(dig(index));
        }
        let reach = if diver {
            self.tuning.diver.reach
        } else {
            self.tuning.sub.reach
        } * PX_PER_M;
        let mut best: Option<(f32, Work)> = None;
        let mut consider = |distance: f32, work: Work, most: f32| {
            if distance <= most && best.is_none_or(|(nearest, _)| distance < nearest) {
                best = Some((distance, work));
            }
        };
        for (index, bag) in self.bags.iter().enumerate() {
            if let Some(body) = self.physics.body(bag.id) {
                consider(sub.distance(body.pos), Work::Bag(index), reach);
            }
        }
        for index in 0..self.relic_form().points.len() {
            if let (Some(_), Some(point)) = (self.rig_point(index), self.attach_point(index)) {
                consider(sub.distance(point), Work::Rig(index), reach);
            }
        }
        // The hook, until the relic is near enough it to hook, comes after a
        // bag or a point in reach, so it never stands between a lift and its vent.
        if let Some(hook) = self.hook_point()
            && self.relic_loose()
        {
            let behind = if self.hook_in_reach() { 0.0 } else { reach };
            consider(sub.distance(hook) + behind, Work::Hook, reach + behind);
        }
        let airlift = if diver {
            reach
        } else {
            self.tuning.airlift.reach * PX_PER_M
        };
        for (index, silt) in self.silt.iter().enumerate() {
            consider(distance_to(sub, silt.cell), dig(index), airlift);
        }
        best.map(|(_, work)| work)
    }

    /// The bag the sub works now, if it works one.
    pub fn worked_bag(&self) -> Option<&Bag> {
        match self.work()? {
            Work::Bag(index) => self.bags.get(index),
            _ => None,
        }
    }

    /// Where the bag over attach point `index` would be: a rope's length straight up.
    fn bag_spot(&self, index: usize) -> Option<Vec2> {
        Some(self.attach_point(index)? - vec2(0.0, self.tuning.bag.rope * PX_PER_M))
    }

    /// Whether silt lies over attach point `index`, between it and its bag.
    pub fn covered(&self, index: usize) -> bool {
        let (Some(point), Some(spot)) = (self.attach_point(index), self.bag_spot(index)) else {
            return false;
        };
        let column = Rect::new(point.x - 2.0, spot.y, 4.0, point.y - 1.0 - spot.y);
        self.silt.iter().any(|silt| silt.cell.overlaps(column))
    }

    /// Whether the water where a bag over attach point `index` would be is free
    /// of rock, silt, the sub and the other bags.
    fn room_above(&self, index: usize) -> bool {
        let Some(spot) = self.bag_spot(index) else {
            return false;
        };
        let size = 2.0 * BAG_RADIUS;
        let rect = Rect::centered(spot, size, size);
        !self.map.blocks(rect)
            && !self.silt.iter().any(|silt| silt.cell.overlaps(rect))
            && (self.physics.body(self.sub.id))
                .is_none_or(|sub| sub.pos.distance(spot) > SUB_RADIUS + BAG_RADIUS)
            && (self.bags.iter()).all(|bag| {
                (self.physics.body(bag.id)).is_none_or(|body| body.pos.distance(spot) > size)
            })
    }

    /// Where a bag rigged to attach point `index` now would be, if one can be:
    /// the relic is loose, the sub has a bag left, the point has none, no silt
    /// covers it, and there is room above it.
    pub fn rig_point(&self, index: usize) -> Option<Vec2> {
        let can = self.relic_loose()
            && (self.bags.len() as u32) < self.bag_count()
            && self.bags.iter().all(|bag| bag.point != index)
            && !self.covered(index)
            && self.room_above(index);
        if can { self.bag_spot(index) } else { None }
    }

    /// Why the sub cannot rig an attach point within its reach, if that is all
    /// that stops it: silt over the point, or no room above it.
    pub fn rig_trouble(&self) -> Option<&'static str> {
        let (sub, _) = self.player()?;
        let reach = if self.diver_out() {
            self.tuning.diver.reach
        } else {
            self.tuning.sub.reach
        } * PX_PER_M;
        if !self.relic_loose() || self.bags.len() as u32 >= self.bag_count() {
            return None;
        }
        (0..self.relic_form().points.len())
            .filter(|&index| self.bags.iter().all(|bag| bag.point != index))
            .filter(|&index| {
                self.attach_point(index)
                    .is_some_and(|p| sub.distance(p) <= reach)
            })
            .find_map(|index| {
                if self.covered(index) {
                    Some("SILT COVERS THE RELIC")
                } else if !self.room_above(index) {
                    Some("NO ROOM ABOVE FOR A BAG")
                } else {
                    None
                }
            })
    }

    /// The litres a bag holds now.
    pub fn bag_volume(&self, bag: &Bag) -> f32 {
        let depth = (self.physics.body(bag.id)).map_or(0.0, |body| depth_of(body.pos.y));
        volume(bag.air, pressure(depth), self.tuning.bag.v_max)
    }

    /// The kilograms a bag lifts now: its volume and its own lift, by the share
    /// of it under water.
    pub fn bag_lift(&self, bag: &Bag) -> f32 {
        let Some(body) = self.physics.body(bag.id) else {
            return 0.0;
        };
        let under = ((body.pos.y + BAG_RADIUS - SURFACE_Y) / (2.0 * BAG_RADIUS)).clamp(0.0, 1.0);
        (self.bag_volume(bag) + self.tuning.bag.base_lift) * under
    }

    /// The kilograms every bag lifts now. Zero with no bag.
    pub fn lift(&self) -> f32 {
        (self.bags.iter()).fold(0.0, |lift, bag| lift + self.bag_lift(bag))
    }

    /// The pixels from a bag's attach point to its middle.
    pub fn rope_length(&self, bag: &Bag) -> Option<f32> {
        let body = self.physics.body(bag.id)?;
        Some(body.pos.distance(self.attach_point(bag.point)?))
    }

    /// Takes every bag out of the water, back aboard the sub.
    pub(crate) fn take_bags(&mut self) {
        for bag in self.bags.drain(..) {
            self.physics.remove(bag.id);
        }
    }

    /// The load's part of a step before the physics moves it: rigging and
    /// hooking, air in and out, weight, lift, drag, the ropes and the cable.
    /// Returns the velocity it gave the relic, in pixels a second, for
    /// `settle_load` to tell a knock by.
    pub(crate) fn work_load(
        &mut self,
        input: &Input,
        pressed: &Input,
        work: Option<Work>,
        events: &mut Vec<Event>,
    ) -> Option<Vec2> {
        match work {
            Some(Work::Rig(index)) if pressed.a => self.rig(index, events),
            Some(Work::Hook) if pressed.a && self.hook_in_reach() => self.hook(events),
            _ => {}
        }
        let worked = match work {
            Some(Work::Bag(index)) => Some(index),
            _ => None,
        };
        let tick = self.tick;
        // The diver's bags fill down the boat's hose, the sub's from its tank.
        let hose = if self.diver_out() {
            Some(self.in_hose_reach())
        } else {
            None
        };
        for index in 0..self.bags.len() {
            let tuning = &self.tuning.bag;
            let bag = &self.bags[index];
            let Some(body) = self.physics.body(bag.id) else {
                continue;
            };
            let (pos, depth) = (body.pos, depth_of(body.pos.y));
            let pressure = pressure(depth);
            let mut air = bag.air;
            let mut venting = false;
            let mut filling = false;
            if worked == Some(index) && input.b {
                venting = air > 0.0;
                air = (air - tuning.vent_rate * pressure * DT).max(0.0);
            } else if worked == Some(index) && input.a {
                let taken = match hose {
                    // Down the hose from the boat's compressor, if it reaches.
                    Some(true) => self.tuning.diver.hose_rate * pressure * DT,
                    Some(false) => 0.0,
                    // Out of the sub's tank.
                    None => {
                        let taken = (tuning.fill_rate * pressure * DT).min(self.dive.air);
                        self.dive.air -= taken;
                        taken
                    }
                };
                air += taken;
                filling = taken > 0.0;
            }
            let most = capacity(pressure, tuning.v_max);
            let spilling = air > most;
            air = air.min(most);
            if pos.y - BAG_RADIUS < SURFACE_Y && air > 0.0 {
                // It broke the surface: it tips, and its air is gone.
                air = 0.0;
                self.bursts.push(Burst::new(GUSH, pos, tick, 2));
                events.push(Event::Broached);
            }
            if (venting || spilling) && tick.is_multiple_of(BUBBLE_EVERY) {
                let rim = pos + vec2(0.0, BAG_RADIUS);
                self.bursts.push(Burst::new(BUBBLES, rim, tick, 0));
            }
            let bag = &mut self.bags[index];
            (bag.air, bag.venting, bag.spilling) = (air, venting, spilling);
            bag.filling = filling;
        }
        if self.crane.hooked {
            self.winch();
        }
        self.pull_load()
    }

    /// Rigs a bag to attach point `index`, if one can be.
    fn rig(&mut self, index: usize, events: &mut Vec<Event>) {
        let Some(pos) = self.rig_point(index) else {
            return;
        };
        let id = self.ids.next_id();
        self.physics.add(id, bag_body(pos, self.tuning.bag.mass));
        self.bags.push(Bag {
            id,
            point: index,
            air: 0.0,
            filling: false,
            venting: false,
            spilling: false,
        });
        events.push(Event::Rigged { point: index });
    }

    /// Weight, lift and drag, then the ropes and the cable, as new velocities.
    fn pull_load(&mut self) -> Option<Vec2> {
        let relic = *self.physics.body(self.relic.id)?;
        let gravity = self.tuning.water.gravity;
        let tuning = &self.tuning.relic;
        let kind = self.relic_kind();
        let form = self.relic_form();
        let (w, h) = (form.w / PX_PER_M, form.h / PX_PER_M);
        let mut load = Load {
            pos: relic.pos / PX_PER_M,
            vel: relic.vel / PX_PER_M,
            spin: relic.spin,
            inv_mass: 1.0 / kind.mass,
            inv_inertia: 12.0 / (kind.mass * (w * w + h * h)),
        };
        load.vel.y += kind.wet_weight * gravity / kind.mass * DT;
        load.vel = dragged(load.vel, tuning.drag_linear, tuning.drag_square, kind.mass);

        let bag_tuning = &self.tuning.bag;
        let mut ends = Vec::new();
        for bag in &self.bags {
            let Some(body) = self.physics.body(bag.id) else {
                continue;
            };
            let mut vel = body.vel / PX_PER_M;
            vel.y -= self.bag_lift(bag) * gravity / bag_tuning.mass * DT;
            vel = dragged(
                vel,
                bag_tuning.drag_linear,
                bag_tuning.drag_square,
                bag_tuning.mass,
            );
            let point = form.points.get(bag.point).copied().unwrap_or(Vec2::ZERO);
            let end = End {
                pos: body.pos / PX_PER_M,
                vel,
                inv_mass: 1.0 / bag_tuning.mass,
            };
            ends.push((
                bag.id,
                crate::relic::turned(point, relic.angle) / PX_PER_M,
                end,
            ));
        }
        let mut crane = End {
            pos: PULLEY / PX_PER_M,
            vel: Vec2::ZERO,
            inv_mass: 0.0,
        };
        let rope = bag_tuning.rope;
        for _ in 0..PASSES {
            for (_, point, end) in &mut ends {
                tie(&mut load, *point, end, rope);
            }
            if self.crane.hooked {
                tie(
                    &mut load,
                    Vec2::ZERO,
                    &mut crane,
                    self.crane.cable / PX_PER_M,
                );
            }
        }

        for (id, _, end) in ends {
            self.physics.set_velocity(id, end.vel * PX_PER_M);
        }
        let aimed = load.vel * PX_PER_M;
        self.move_relic(aimed, load.spin);
        Some(aimed)
    }
}
