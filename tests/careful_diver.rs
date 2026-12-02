//! M4's check from the boat: a careful diver alone, with no sub, digs out the
//! reef's relic by hand, rigs it, lifts it on bags filled down the boat's hose
//! to the crane's hook, hooks it, and climbs aboard at the ladder once it is
//! aboard, with air to spare.
//!
//! A pilot flies the diver from the state, as the careful sub's does: down to
//! the mound, fans the silt off the relic top down, rigs a bag to each attach
//! point, fills them in turn until the relic is light, then fills the low bag
//! and vents the high one to bring it up slow and level to the hook. The input
//! it made is replayed as a script, and written to
//! `out/test/careful_diver_KIND.json` for `cargo sim run --set start=reef
//! --set relic.kind=KIND --script`.

mod common;

use common::with_relic;
use engine::prelude::*;
use reclaimer::{Ending, Event, Fate, PX_PER_M, SURFACE_Y, Work, World, diver};

/// The ascent the pilot holds, in meters a second.
const ASCENT: f32 = 0.4;

/// Where the diver waits to climb aboard, at the ladder.
const LADDER: Vec2 = Vec2 {
    x: diver::LADDER.x,
    y: SURFACE_Y + 1.0,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Down to above the mound.
    Descend,
    /// Fan the silt over the relic and beside it, top down.
    Dig,
    /// Rig a bag to this attach point.
    Rig(usize),
    /// Fill the bags in turn until the relic is light on the seabed.
    Lighten,
    /// Fill the low bag and vent the high one, up to the hook.
    Lift,
    /// Hook the crane.
    Hook,
    /// To the ladder; climb aboard once the relic is.
    Aboard,
    /// Up to the ladder to fill the tank, then back to the phase it left.
    Refill,
}

struct Pilot {
    phase: Phase,
    toggle: bool,
    filling: Option<(usize, f32)>,
    end: usize,
    dwell: u32,
    /// The phase to go back to once the tank is full.
    resume: Option<Phase>,
}

fn diver(world: &World) -> (Vec2, Vec2) {
    let body = world
        .physics
        .body(world.diver.id)
        .expect("the diver's body");
    (body.pos, body.vel)
}

/// Buttons that swim the diver toward `target`, no faster than `speed` pixels
/// a second.
fn swim(world: &World, target: Vec2, speed: f32) -> Input {
    let (pos, vel) = diver(world);
    let offset = target - pos;
    let wanted = vec2(
        (offset.x * 2.0).clamp(-speed, speed),
        (offset.y * 2.0).clamp(-speed, speed),
    );
    let error = wanted - vel;
    Input {
        right: error.x > 0.5,
        left: error.x < -0.5,
        down: error.y > 0.5,
        up: error.y < -0.5,
        ..Input::NONE
    }
}

/// The middles of the bags.
fn bag_spots(world: &World) -> Vec<Vec2> {
    (world.bags.iter())
        .filter_map(|bag| world.physics.body(bag.id).map(|body| body.pos))
        .collect()
}

/// Swims toward `target`, up and over any bag that lies between, so as not to
/// push them about: they pull on the relic.
fn go(world: &World, target: Vec2, speed: f32) -> Input {
    let (pos, _) = diver(world);
    let bags = bag_spots(world);
    let (low, high) = (pos.x.min(target.x), pos.x.max(target.x));
    let between = (bags.iter()).any(|bag| bag.x > low - 9.0 && bag.x < high + 9.0)
        && (pos.x - target.x).abs() > 4.0;
    if let Some(top) = bags.iter().map(|bag| bag.y).reduce(f32::min)
        && between
    {
        let above = top - 15.0;
        if pos.y < above - 6.0 {
            // Well over them already.
            return swim(world, target, speed);
        }
        if pos.y > above + 3.0 {
            return swim(world, vec2(pos.x, above), speed);
        }
        return swim(world, vec2(target.x, above), speed);
    }
    swim(world, target, speed)
}

fn side(world: &World, point: usize) -> f32 {
    if world.relic_form().points[point].x < 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// Where the diver works bag `index` from: just over the bags, a little to
/// that bag's side, so both are in reach and it crosses between them in a
/// moment, clear of their tops as they rise.
fn beside(world: &World, index: usize) -> Vec2 {
    let spots = bag_spots(world);
    let mid = spots.iter().map(|bag| bag.x).sum::<f32>() / spots.len() as f32;
    let top = spots.iter().map(|bag| bag.y).fold(f32::MAX, f32::min);
    let bag = world
        .physics
        .body(world.bags[index].id)
        .expect("the bag's body")
        .pos;
    let half = (bag.x - mid).abs();
    if half >= 12.0 {
        // Far apart, as on the column: between them, beside this one.
        return vec2(bag.x - (bag.x - mid).signum() * 11.0, bag.y);
    }
    let lean = (bag.x - mid).signum() * half.min(3.0);
    vec2(mid + lean, top - 14.0)
}

/// The next cell of silt to fan: the top one of those over and beside the relic.
fn dig_target(world: &World) -> Option<(usize, Rect)> {
    let relic = world.relic_rect()?;
    let area = Rect::new(relic.x - 12.0, relic.y - 30.0, relic.w + 24.0, 40.0);
    (world.silt.iter().enumerate())
        .filter(|(_, silt)| silt.cell.overlaps(area))
        .map(|(index, silt)| (index, silt.cell))
        .min_by(|(_, a), (_, b)| (a.y, a.x).partial_cmp(&(b.y, b.x)).expect("numbers"))
}

impl Pilot {
    fn press(&mut self) -> bool {
        self.toggle = !self.toggle;
        self.toggle
    }

    fn input(&mut self, world: &World) -> Input {
        let (pos, _) = diver(world);
        if world.relic.fate.is_some() || world.crane.hooked {
            self.phase = Phase::Aboard;
        }
        // Low on air before the lift, back up to the ladder to fill the tank:
        // the lift itself must not be left half done.
        let share = world.diver.air / world.tuning.diver.tank;
        let low = match self.phase {
            Phase::Descend | Phase::Dig | Phase::Rig(_) => share < 0.3,
            Phase::Lighten => share < 0.55,
            _ => false,
        };
        if low {
            self.resume = Some(self.phase);
            self.phase = Phase::Refill;
        }
        if self.phase == Phase::Refill {
            if share >= 0.999 {
                self.phase = self.resume.take().unwrap_or(Phase::Descend);
                self.filling = None;
            } else {
                return go(world, LADDER, 18.0);
            }
        }
        if self.phase == Phase::Aboard {
            return Input {
                start: world.docked() && world.relic.fate.is_some() && self.press(),
                ..go(world, LADDER, 18.0)
            };
        }
        let Some(relic) = world.physics.body(world.relic.id) else {
            return Input::NONE;
        };
        let (relic_pos, relic_vel) = (relic.pos, relic.vel);
        let form = world.relic_form();
        let over = relic_pos.y - form.h / 2.0 - 36.0;
        match self.phase {
            Phase::Descend => {
                let target = vec2(relic_pos.x, over);
                if pos.distance(target) < 3.0 {
                    self.phase = Phase::Dig;
                }
                swim(world, target, 18.0)
            }
            Phase::Dig => {
                let Some((index, cell)) = dig_target(world) else {
                    self.phase = Phase::Rig(0);
                    return Input::NONE;
                };
                let hover = vec2(cell.center().x, cell.y - 5.0);
                let there = pos.distance(hover) < 2.5 && world.work() == Some(Work::Fan(index));
                // Between cells, just over the silt that is left.
                let relic_top = (world.relic_rect())
                    .filter(|rect| pos.x > rect.x - 8.0 && pos.x < rect.right() + 8.0)
                    .map_or(f32::MAX, |rect| rect.y);
                let top = (world.silt.iter())
                    .filter(|silt| (silt.cell.center().x - pos.x).abs() < 12.0)
                    .map(|silt| silt.cell.y)
                    .fold((hover.y + 5.0).min(relic_top), f32::min);
                let clear = top - 6.0;
                let way = if (pos.x - hover.x).abs() > 2.0 && pos.y > clear + 1.0 {
                    vec2(pos.x, clear)
                } else if (pos.x - hover.x).abs() > 2.0 {
                    vec2(hover.x, clear.min(hover.y))
                } else {
                    hover
                };
                Input {
                    a: there,
                    ..swim(world, way, 12.0)
                }
            }
            Phase::Rig(point) => {
                if world.bags.iter().any(|bag| bag.point == point) {
                    let next = point + 1;
                    self.phase = if next < form.points.len() {
                        Phase::Rig(next)
                    } else {
                        Phase::Lighten
                    };
                    return Input::NONE;
                }
                let at = world.attach_point(point).expect("the point");
                let spot = at + vec2(side(world, point) * 12.0, -8.0);
                let ready = pos.distance(spot) < 2.0 && world.work() == Some(Work::Rig(point));
                let press = ready && self.press();
                Input {
                    a: press,
                    ..go(world, spot, 12.0)
                }
            }
            Phase::Lighten => {
                let count = world.bags.len();
                let share = (world.relic_kind().wet_weight - 6.0) / count as f32;
                let lifts: Vec<f32> = world.bags.iter().map(|bag| world.bag_lift(bag)).collect();
                if let Some((index, until)) = self.filling
                    && lifts[index] >= until
                {
                    self.filling = None;
                }
                if self.filling.is_none() {
                    let (index, least) = (lifts.iter().copied().enumerate())
                        .min_by(|a, b| a.1.partial_cmp(&b.1).expect("numbers"))
                        .expect("a bag");
                    if least >= share {
                        self.phase = Phase::Lift;
                        return Input::NONE;
                    }
                    self.filling = Some((index, share.min(least + share / 2.0)));
                }
                let (index, _) = self.filling.expect("a bag to fill");
                let spot = beside(world, index);
                let worked = world.worked_bag().map(|bag| bag.id) == Some(world.bags[index].id);
                Input {
                    a: worked && pos.distance(spot) < 3.0,
                    ..go(world, spot, 12.0)
                }
            }
            Phase::Lift => {
                let hook = world.hook_point().expect("the hook");
                let reach = world.tuning.crane.hook_reach * PX_PER_M;
                let rate = -relic_vel.y / PX_PER_M;
                // Near the hook and rising slowly: leave the bags and hook it
                // as it comes, before it can drift.
                if relic_pos.distance(hook) < reach + 10.0 && (0.05..0.45).contains(&rate) {
                    self.phase = Phase::Hook;
                }
                let below = relic_pos.y - (hook.y - 4.0);
                let target = (below * 0.012).clamp(-0.2, ASCENT);
                let count = world.bags.len();
                let weight = world.relic_kind().wet_weight;
                let wanted = weight + 3.0 + 20.0 * (target - rate);
                let height = |index: usize| {
                    world
                        .attach_point(world.bags[index].point)
                        .expect("a point")
                        .y
                };
                let mean = (0..count).map(height).sum::<f32>() / count as f32;
                let off = |index: usize| {
                    let share = wanted / count as f32 + 2.0 * (height(index) - mean);
                    world.bag_lift(&world.bags[index]) - share
                };
                self.dwell = self.dwell.saturating_sub(1);
                if self.end >= count {
                    self.end = 0;
                }
                let other = (self.end + 1) % count;
                if off(self.end).abs() < 1.0 && off(other).abs() > 2.0 && self.dwell == 0 {
                    self.end = other;
                    self.dwell = 30;
                }
                let index = self.end;
                let spot = beside(world, index);
                let worked = world.worked_bag().map(|bag| bag.id) == Some(world.bags[index].id);
                let ready = worked && pos.distance(spot) < 4.0;
                Input {
                    a: ready && off(index) < -1.0,
                    b: ready && off(index) > 1.0,
                    ..go(world, spot, 18.0)
                }
            }
            Phase::Hook => {
                let hook = world.hook_point().expect("the hook");
                let reach = world.tuning.crane.hook_reach * PX_PER_M;
                let rate = -relic_vel.y / PX_PER_M;
                let gone =
                    relic_pos.y < hook.y - reach + 4.0 || relic_pos.distance(hook) > reach + 14.0;
                if gone || !(-0.3..0.7).contains(&rate) {
                    self.phase = Phase::Lift;
                }
                // Near the hook, clear of the bags over the relic: between them
                // if they are far apart, else on the hook's left.
                let spots = bag_spots(world);
                let wide = spots.iter().any(|bag| (bag.x - relic_pos.x).abs() >= 12.0);
                let spot = if wide {
                    relic_pos + vec2(-4.0, -12.0)
                } else {
                    hook + vec2(-14.0, 4.0)
                };
                let ready = pos.distance(spot) < 6.0
                    && world.work() == Some(Work::Hook)
                    && world.hook_in_reach();
                let press = ready && self.press();
                Input {
                    a: press,
                    ..go(world, spot, 18.0)
                }
            }
            Phase::Aboard | Phase::Refill => unreachable!("the ladder is swum to above"),
        }
    }
}

/// Dives the reef with a relic of `kind` until the dive ends or `limit` steps.
fn dive_the_reef(kind: &str, limit: u32) -> (World, Vec<Event>, Script, f32, Phase) {
    let mut world = World::new(1, with_relic("reef", kind));
    let mut pilot = Pilot {
        phase: Phase::Descend,
        toggle: false,
        filling: None,
        end: 0,
        dwell: 0,
        resume: None,
    };
    let mut events = Vec::new();
    let mut script = Script::new();
    let mut fastest: f32 = 0.0;
    while world.payoff.is_none() && world.tick < limit {
        let input = pilot.input(&world);
        script = script.then(input, 1);
        world.step(&input, &mut events);
        if let Err(violation) = check_state(&world) {
            panic!("step {} in {:?}: {violation:?}", world.tick, pilot.phase);
        }
        fastest = fastest.max(world.readout().ascent_rate);
    }
    (world, events, script, fastest, pilot.phase)
}

fn careful_diver(kind: &str) {
    let (world, events, script, fastest, phase) = dive_the_reef(kind, 8 * 60 * HZ);
    let Some(Fate::Recovered { condition, frames }) = world.relic.fate else {
        panic!(
            "the {kind} was not recovered by step {} in {phase:?}: {:?}, readout {:?}, \
             diver air {}, events {events:?}",
            world.tick,
            world.relic.fate,
            world.readout(),
            world.diver.air
        );
    };
    assert_eq!(condition, 100.0, "the {kind} was harmed: {events:?}");
    assert!(
        !events
            .iter()
            .any(|event| matches!(event, Event::Knocked { .. } | Event::Broached)),
        "the {kind} was knocked or a bag broached: {events:?}"
    );
    assert!(
        fastest <= world.tuning.crane.safe_rate,
        "the {kind} rose at {fastest} m/s"
    );
    let payoff = world.payoff.as_ref().expect("the dive ended");
    assert_eq!(payoff.ending, Ending::Surfaced, "{payoff:?}");
    assert!(payoff.lines[0].kept, "{payoff:?}");
    let seconds = frames / HZ;
    eprintln!(
        "careful diver, {kind}: aboard {seconds} s, dive {} s, earned {}",
        payoff.frames / HZ,
        payoff.total
    );

    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/test");
    std::fs::create_dir_all(&folder).expect("the folder out/test");
    let json = serde_json::to_string(&script).expect("the script as JSON");
    std::fs::write(folder.join(format!("careful_diver_{kind}.json")), json)
        .expect("the script's file");

    let run = Run::<World>::new(1, with_relic("reef", kind), script);
    if let Err(failure) = check_per_step(&run) {
        panic!("the replayed dive fails a check: {failure:?}");
    }
    let mut runner = run.runner();
    runner.run_to(run.end());
    assert_eq!(runner.state().payoff, world.payoff);
    for goal in ["dug", "hooked", "recovered_whole", "surfaced_with_relic"] {
        assert!(
            holds(runner.state(), goal),
            "the replay never reached {goal}"
        );
    }
}

#[test]
fn a_careful_diver_recovers_the_tablet_from_the_reef() {
    careful_diver("tablet");
}

#[test]
fn a_careful_diver_recovers_the_vase_from_the_reef() {
    careful_diver("vase");
}

#[test]
fn a_careful_diver_recovers_the_column_from_the_reef() {
    careful_diver("column");
}
