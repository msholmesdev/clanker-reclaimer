//! What the tests share: a world at a start, and a script run on it.

#![allow(dead_code)]

use engine::prelude::*;
use reclaimer::{Event, Tuning, World};

/// The default tuning, starting at `start`.
pub fn tuning(start: &str) -> Tuning {
    Tuning {
        start: start.to_string(),
        ..Tuning::default()
    }
}

/// The world and the events after a script, from seed 1.
pub fn play(tuning: Tuning, script: &str) -> (World, Vec<(u64, Event)>) {
    let script = Script::parse_inline(script).expect("a valid inline script");
    let run = Run::<World>::new(1, tuning, script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let events = (runner.events().iter())
        .map(|framed| (framed.frame, framed.event.clone()))
        .collect();
    (runner.into_state(), events)
}

/// The text of every HUD command of the world's frame, in draw order.
pub fn hud_text(world: &World) -> Vec<String> {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list.tagged("hud")
        .filter_map(|command| match &command.op {
            Op::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// Steps a world through a script, and returns the events.
pub fn drive(world: &mut World, script: &str) -> Vec<Event> {
    let script = Script::parse_inline(script).expect("a valid inline script");
    let mut events = Vec::new();
    for frame in 0..script.len() {
        world.step(&script.input_at(frame), &mut events);
    }
    events
}

/// Moves a piece of salvage so its middle is on the sub.
pub fn salvage_on_sub(world: &mut World, index: usize) {
    let sub = world.physics.body(world.sub.id).expect("the sub's body").pos;
    world.salvage[index].pos = sub + vec2(0.0, reclaimer::salvage::LIFT);
}
