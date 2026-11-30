//! M1's last check: a careful lift succeeds in about two minutes, with the relic
//! whole and nothing going wrong on the way.
//!
//! A script cannot vent by feel, so a pilot flies the dive from the state, as a
//! careful player would: down the shaft and under the overhang, rig, fill until
//! the relic is light, push it along the seabed into the shaft, then lift it and
//! vent to hold a slow ascent. The input it made is then replayed as a script.

mod common;

use engine::prelude::*;
use reclaimer::{Event, Outcome, PX_PER_M, Tuning, World};

/// The ascent the pilot holds, in meters a second, and how far it lets it wander.
const ASCENT: f32 = 0.6;
const SLACK: f32 = 0.12;

/// The x the pilot pushes the relic to: in the open shaft, clear of the overhang.
const SHAFT_X: f32 = 108.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Phase {
    /// Fly to each point in turn: down the shaft, across, and down behind the relic.
    Approach(usize),
    Rig,
    /// Fill until the relic is light on the seabed.
    Lighten,
    /// Push it left along the seabed.
    Push,
    /// Fly up beside the bag, where the lift will not meet the sub.
    Clear,
    /// Fill until it leaves the seabed, then vent to hold the ascent.
    Lift,
}

struct Pilot {
    phase: Phase,
    /// Steps the `a` of the rig has been up, so the press is a new one.
    wait: u32,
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

impl Pilot {
    fn input(&mut self, world: &World) -> Input {
        let sub = world.physics.body(world.sub.id).expect("the sub's body").pos;
        let Some(relic) = world.physics.body(world.relic.id) else {
            return Input::NONE;
        };
        let (relic_pos, relic_vel) = (relic.pos, relic.vel);
        let seabed_y = relic_pos.y - 2.0;
        let behind = vec2(relic_pos.x + 28.0, seabed_y);
        match self.phase {
            Phase::Approach(leg) => {
                let route = [
                    vec2(sub.x, 340.0),
                    vec2(behind.x, 340.0),
                    behind,
                ];
                if sub.distance(route[leg]) < 3.0 {
                    self.phase = if leg + 1 < route.len() {
                        Phase::Approach(leg + 1)
                    } else {
                        Phase::Rig
                    };
                }
                fly(world, route[leg], 40.0)
            }
            Phase::Rig => {
                self.wait += 1;
                if world.bag.is_some() {
                    self.phase = Phase::Lighten;
                }
                Input {
                    a: self.wait == 2,
                    ..Input::NONE
                }
            }
            Phase::Lighten => {
                let light = world.lift() >= world.tuning.relic.wet_weight - 12.0;
                if light {
                    self.phase = Phase::Push;
                }
                Input {
                    a: !light && self.wait_more(),
                    ..fly(world, behind, 10.0)
                }
            }
            Phase::Push => {
                if relic_pos.x <= SHAFT_X {
                    self.phase = Phase::Clear;
                }
                fly(world, vec2(0.0, seabed_y), 6.0)
            }
            Phase::Clear => {
                let bag = world.work_point().expect("a bag");
                let beside = bag + vec2(24.0, 6.0);
                if sub.distance(beside) < 2.0 && relic_vel.length() < 1.0 {
                    self.phase = Phase::Lift;
                }
                fly(world, beside, 10.0)
            }
            Phase::Lift => {
                let bag = world.work_point().expect("a bag");
                let rate = -relic_vel.y / PX_PER_M;
                Input {
                    a: rate < ASCENT - SLACK,
                    b: rate > ASCENT + SLACK,
                    ..fly(world, bag + vec2(24.0, 6.0), 40.0)
                }
            }
        }
    }

    /// True from the third step after the rig, so `a` was up between the press
    /// that rigged and the hold that fills.
    fn wait_more(&mut self) -> bool {
        self.wait += 1;
        self.wait > 4
    }
}

/// Flies the dive until it ends or `limit` steps pass. Returns the world, the
/// events, the input of every step, and the fastest the relic rose, in meters a
/// second.
fn fly_the_dive(limit: u32) -> (World, Vec<Event>, Script, f32) {
    let mut world = World::new(1, Tuning::default());
    let mut pilot = Pilot {
        phase: Phase::Approach(0),
        wait: 0,
    };
    let mut events = Vec::new();
    let mut script = Script::new();
    let mut fastest: f32 = 0.0;
    while world.outcome.is_none() && world.tick < limit {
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

#[test]
fn a_careful_lift_recovers_the_relic_whole_in_about_two_minutes() {
    let (world, events, script, fastest) = fly_the_dive(4 * 60 * HZ);
    let Some(Outcome::Recovered { condition, frames }) = world.outcome else {
        panic!(
            "the dive did not end with the relic recovered by step {}: {:?}, readout {:?}",
            world.tick,
            world.outcome,
            world.readout()
        );
    };
    assert_eq!(condition, 100.0, "the relic was harmed: {events:?}");
    assert!(
        !events.iter().any(|event| matches!(event, Event::Knocked { .. })),
        "the relic was knocked: {events:?}"
    );
    assert!(
        fastest <= world.tuning.crane.safe_rate,
        "the relic rose at {fastest} m/s"
    );
    let seconds = frames / HZ;
    assert!(
        (90..=180).contains(&seconds),
        "the lift took {seconds} s, not about two minutes"
    );

    // The dive as a script, to watch: `cargo sim run --script
    // out/test/careful_lift.json --sheet every:600`.
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("out/test");
    std::fs::create_dir_all(&folder).expect("the folder out/test");
    let json = serde_json::to_string(&script).expect("the script as JSON");
    std::fs::write(folder.join("careful_lift.json"), json).expect("the script's file");

    // The same input as a script gives the same end, under every per-step check.
    let run = Run::<World>::new(1, Tuning::default(), script);
    if let Err(failure) = check_per_step(&run) {
        panic!("the replayed dive fails a check: {failure:?}");
    }
    let mut runner = run.runner();
    runner.run_to(run.end());
    assert_eq!(runner.state().outcome, world.outcome);
    assert!(holds(runner.state(), "recovered_whole"));
}
