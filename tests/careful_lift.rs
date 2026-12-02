//! The checks M1, M2 and M3 end on: a careful dive recovers each kind of relic
//! whole, with nothing going wrong on the way, and ends at the barge with air
//! and hull to spare and the relic paid for.
//!
//! A script cannot vent by feel, so a pilot flies the dive from the state, as a
//! careful player would: down the shaft and under the overhang, airlift the
//! silt off the relic and away from its left side, pulsing the airlift next to
//! it, rig a bag to each attach point, fill them in turn until the relic is
//! light, push it along the seabed into the shaft, then lift it to the crane's
//! hook, filling the low end and venting the high one to hold a slow, level
//! ascent. Hooked, the crane winches it aboard while the sub docks at the barge.
//! The input it made is then replayed as a script.

mod common;

use common::with_relic;
use engine::prelude::*;
use reclaimer::sub::SUB_RADIUS;
use reclaimer::{Ending, Event, Fate, PX_PER_M, SURFACE_Y, Work, World};

/// The ascent the pilot holds, in meters a second.
const ASCENT: f32 = 0.5;

/// The x the pilot pushes the relic to: in the open shaft, near under the hook.
const SHAFT_X: f32 = 120.0;

/// Where the sub waits to dock, under the barge.
const DOCK: Vec2 = Vec2 {
    x: 74.0,
    y: SURFACE_Y + 3.0,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Fly to each point in turn: down the shaft and across under the overhang.
    Approach(usize),
    /// Airlift the silt over the relic and beside it, top down.
    Dig,
    /// Rig a bag to this attach point.
    Rig(usize),
    /// Fill the bags in turn until the relic is light on the seabed.
    Lighten,
    /// Get behind it, then push it left along the seabed.
    Push,
    /// Fill the low bag and vent the high one, to bring it level to the hook.
    Lift,
    /// Hook the crane.
    Hook,
    /// To the barge; surface once the relic is aboard.
    Dock,
}

struct Pilot {
    phase: Phase,
    /// Flips each step a button is to be pressed, so each press is a new one.
    toggle: bool,
    /// The bag being filled while lightening, and the lift to fill it to.
    filling: Option<(usize, f32)>,
    /// The bag worked in the lift, and steps before the sub crosses to the other.
    end: usize,
    dwell: u32,
    /// Whether the sub has come up behind the relic to push it.
    pushing: bool,
}

/// Buttons that fly the sub toward `target`, no faster than `speed` pixels a second.
fn fly(world: &World, target: Vec2, speed: f32) -> Input {
    let sub = world.physics.body(world.sub.id).expect("the sub's body");
    let offset = target - sub.pos;
    let wanted = vec2(
        (offset.x * 1.5).clamp(-speed, speed),
        (offset.y * 1.5).clamp(-speed, speed),
    );
    let error = wanted - sub.vel;
    Input {
        right: error.x > 1.0,
        left: error.x < -1.0,
        down: error.y > 1.0,
        up: error.y < -1.0,
        ..Input::NONE
    }
}

fn sub_pos(world: &World) -> Vec2 {
    world
        .physics
        .body(world.sub.id)
        .expect("the sub's body")
        .pos
}

/// The middles of the bags.
fn bag_spots(world: &World) -> Vec<Vec2> {
    (world.bags.iter())
        .filter_map(|bag| world.physics.body(bag.id).map(|body| body.pos))
        .collect()
}

/// Flies toward `target`, over the bags when they lie between.
fn go(world: &World, target: Vec2, speed: f32) -> Input {
    let sub = sub_pos(world);
    let bags = bag_spots(world);
    if let Some(top) = bags.iter().map(|bag| bag.y).reduce(f32::min) {
        let mid = bags.iter().map(|bag| bag.x).sum::<f32>() / bags.len() as f32;
        let above = top - 20.0;
        let crossing = (sub.x - mid).signum() != (target.x - mid).signum()
            && (sub.x - mid).abs() > 2.0
            && sub.y > above - 6.0;
        if crossing {
            // The bags may be rising: aim above where they are.
            return if sub.y > above + 8.0 {
                fly(world, vec2(sub.x, above - 6.0), speed)
            } else {
                fly(world, vec2(target.x, above - 6.0), speed)
            };
        }
    }
    fly(world, target, speed)
}

/// -1 for an attach point on the relic's left, 1 for one on its right or middle.
fn side(world: &World, point: usize) -> f32 {
    if world.relic_form().points[point].x < 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// Where the sub works bag `index` from: beside it, on its outer side.
fn beside(world: &World, index: usize) -> Vec2 {
    let bag = &world.bags[index];
    let pos = world.physics.body(bag.id).expect("the bag's body").pos;
    pos + vec2(side(world, bag.point) * 18.0, 4.0)
}

/// The silt to clear: over the relic, beside it, and on its way left.
fn dig_area(world: &World) -> Option<Rect> {
    let relic = world.relic_rect()?;
    Some(Rect::new(relic.x - 40.0, relic.y - 30.0, relic.w + 56.0, 60.0))
}

/// The next cell of silt to fly to: the top one of the dig.
fn dig_target(world: &World) -> Option<(usize, Rect)> {
    let area = dig_area(world)?;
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
        let sub = sub_pos(world);
        if world.relic.fate.is_some() || world.crane.hooked {
            self.phase = Phase::Dock;
        }
        if self.phase == Phase::Dock {
            return Input {
                start: world.docked() && world.relic.fate.is_some(),
                ..go(world, DOCK, 40.0)
            };
        }
        let Some(relic) = world.physics.body(world.relic.id) else {
            return Input::NONE;
        };
        let (relic_pos, relic_vel) = (relic.pos, relic.vel);
        let form = world.relic_form();
        let seabed_y = relic_pos.y + form.h / 2.0 - 8.0;
        match self.phase {
            Phase::Approach(leg) => {
                let route = [vec2(sub.x, 300.0), vec2(relic_pos.x, 300.0)];
                if sub.distance(route[leg]) < 3.0 {
                    self.phase = if leg + 1 < route.len() {
                        Phase::Approach(leg + 1)
                    } else {
                        Phase::Dig
                    };
                }
                fly(world, route[leg], 40.0)
            }
            Phase::Dig => {
                let Some((index, cell)) = dig_target(world) else {
                    self.phase = Phase::Rig(0);
                    return Input::NONE;
                };
                // Silt of the dig in the airlift's reach: hold still and draw it
                // off, pulsed where it touches the relic.
                if let (Some(Work::Airlift(worked)), Some(area)) = (world.work(), dig_area(world))
                    && world.silt[worked].cell.overlaps(area)
                {
                    let tuning = &world.tuning.airlift;
                    let gentle = world.airlift.suction + tuning.ramp * DT <= tuning.gentle;
                    return Input {
                        a: !world.next_to_relic(world.silt[worked].cell) || gentle,
                        ..fly(world, sub, 20.0)
                    };
                }
                let hover = vec2(cell.center().x, cell.y - SUB_RADIUS - 5.0);
                let there = sub.distance(hover) < 2.5 && world.work() == Some(Work::Airlift(index));
                // Between cells, over the relic, clear of its top.
                let clear = world.relic_rect().expect("the relic").y - SUB_RADIUS - 5.0;
                let way = if (sub.x - hover.x).abs() > 3.0 && sub.y > clear + 2.0 {
                    vec2(sub.x, clear)
                } else if (sub.x - hover.x).abs() > 3.0 {
                    vec2(hover.x, clear.min(hover.y))
                } else {
                    hover
                };
                let tuning = &world.tuning.airlift;
                let gentle = world.airlift.suction + tuning.ramp * DT <= tuning.gentle;
                Input {
                    a: there && (!world.next_to_relic(cell) || gentle),
                    ..fly(world, way, 20.0)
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
                let spot = at + vec2(side(world, point) * 16.0, -20.0);
                let ready = sub.distance(spot) < 2.0 && world.work() == Some(Work::Rig(point));
                let press = ready && self.press();
                Input {
                    a: press,
                    ..go(world, spot, 20.0)
                }
            }
            Phase::Lighten => {
                let count = world.bags.len();
                let share = (world.relic_kind().wet_weight - 12.0) / count as f32;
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
                        self.phase = Phase::Push;
                        return Input::NONE;
                    }
                    self.filling = Some((index, share.min(least + share / 2.0)));
                }
                let (index, _) = self.filling.expect("a bag to fill");
                let spot = beside(world, index);
                let worked = world.worked_bag().map(|bag| bag.id) == Some(world.bags[index].id);
                Input {
                    a: worked && sub.distance(spot) < 3.0,
                    ..go(world, spot, 20.0)
                }
            }
            Phase::Push => {
                let right = relic_pos.x + form.w / 2.0;
                let behind = vec2(right + SUB_RADIUS + 5.0, seabed_y);
                if relic_pos.x <= SHAFT_X {
                    self.phase = Phase::Lift;
                }
                if sub.distance(behind) < 2.0 {
                    self.pushing = true;
                }
                let gap = sub.x - SUB_RADIUS - right;
                if !self.pushing {
                    go(world, behind, 20.0)
                } else if gap > 1.0 {
                    // Up to it at a touch, then push.
                    fly(world, vec2(0.0, seabed_y), 1.5)
                } else {
                    // Slower for a fragile one: bursts of thrust jolt it.
                    let speed = 6.0 * world.relic_kind().fragile_above.min(1.0);
                    fly(world, vec2(0.0, seabed_y), speed)
                }
            }
            Phase::Lift => {
                let hook = world.hook_point().expect("the hook");
                let reach = world.tuning.crane.hook_reach * PX_PER_M;
                let rate = -relic_vel.y / PX_PER_M;
                if relic_pos.distance(hook) < reach - 6.0 && rate.abs() < 0.3 {
                    self.phase = Phase::Hook;
                }
                let below = relic_pos.y - (hook.y + 2.0);
                let target = (below * 0.012).clamp(-0.2, ASCENT);
                // Each bag's wanted lift: a share of the weight and the drag at
                // the wanted ascent, more as it rises too slowly, and more for
                // the low end. The sub fills or vents the bag it is at toward
                // its share, and crosses once it is right and the other is not.
                let count = world.bags.len();
                let weight = world.relic_kind().wet_weight;
                let wanted = weight + 6.0 + 25.0 * (target - rate);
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
                if off(self.end).abs() < 1.5 && off(other).abs() > 3.0 && self.dwell == 0 {
                    self.end = other;
                    self.dwell = 30;
                }
                let index = self.end;
                let spot = beside(world, index);
                let worked = world.worked_bag().map(|bag| bag.id) == Some(world.bags[index].id);
                let ready = worked && sub.distance(spot) < 4.0;
                Input {
                    a: ready && off(index) < -1.5,
                    b: ready && off(index) > 1.5,
                    ..go(world, spot, 40.0)
                }
            }
            Phase::Hook => {
                let hook = world.hook_point().expect("the hook");
                let reach = world.tuning.crane.hook_reach * PX_PER_M;
                if relic_pos.distance(hook) > reach - 2.0 {
                    self.phase = Phase::Lift;
                }
                let spot = hook + vec2(16.0, 0.0);
                let ready = sub.distance(spot) < 3.0
                    && world.work() == Some(Work::Hook)
                    && world.hook_in_reach();
                let press = ready && self.press();
                Input {
                    a: press,
                    ..go(world, spot, 30.0)
                }
            }
            Phase::Dock => unreachable!("the dock is flown above"),
        }
    }
}

/// Flies the dive with a relic of `kind` until it ends or `limit` steps pass.
/// Returns the world, the events, the input of every step, and the fastest the
/// relic rose, in meters a second.
fn fly_the_dive(kind: &str, limit: u32) -> (World, Vec<Event>, Script, f32) {
    let mut world = World::new(1, with_relic("dive", kind));
    let mut pilot = Pilot {
        phase: Phase::Approach(0),
        toggle: false,
        filling: None,
        end: 0,
        dwell: 0,
        pushing: false,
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
    (world, events, script, fastest)
}

/// The careful dive with a relic of `kind`: recovered whole, the dive docked
/// with air and hull to spare, and the replay the same under every check.
fn careful_dive(kind: &str) {
    let (world, events, script, fastest) = fly_the_dive(kind, 6 * 60 * HZ);
    let Some(Fate::Recovered { condition, frames }) = world.relic.fate else {
        panic!(
            "the {kind} was not recovered by step {}: {:?}, readout {:?}, events {events:?}",
            world.tick,
            world.relic.fate,
            world.readout()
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
    let seconds = frames / HZ;
    assert!(seconds <= 300, "the {kind} took {seconds} s to come aboard");

    // Then the dive: docked with air and hull to spare, and the relic paid for.
    let payoff = world.payoff.as_ref().expect("the dive ended");
    assert_eq!(payoff.ending, Ending::Surfaced, "{payoff:?}");
    assert!(
        payoff.air > 0.1,
        "the dive ended with {:.0}% of its air",
        payoff.air * 100.0
    );
    assert!(
        payoff.hull > 0.4,
        "the dive ended with {:.0}% of its hull",
        payoff.hull * 100.0
    );
    assert!(
        payoff.air < 0.6,
        "a careful dive left {:.0}% of the air: no pressure",
        payoff.air * 100.0
    );
    let relic = &payoff.lines[0];
    assert!(
        relic.kept && relic.value == world.relic_kind().value,
        "{payoff:?}"
    );
    let total = payoff.frames / HZ;
    eprintln!(
        "careful {kind}: aboard {seconds} s, dive {total} s, air {:.0}%, hull {:.0}%, earned {}",
        payoff.air * 100.0,
        payoff.hull * 100.0,
        payoff.total
    );

    // The dive as a script, to watch: `cargo sim run --set relic.kind=tablet
    // --script out/test/careful_tablet.json --sheet every:900`.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/test");
    std::fs::create_dir_all(&folder).expect("the folder out/test");
    let json = serde_json::to_string(&script).expect("the script as JSON");
    std::fs::write(folder.join(format!("careful_{kind}.json")), json).expect("the script's file");

    // The same input as a script gives the same end, under every per-step check.
    let run = Run::<World>::new(1, with_relic("dive", kind), script);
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
fn a_careful_dive_recovers_the_tablet_whole() {
    careful_dive("tablet");
}

#[test]
fn a_careful_dive_recovers_the_column_whole_and_level() {
    careful_dive("column");
}

#[test]
fn a_careful_dive_recovers_the_vase_whole() {
    careful_dive("vase");
}
