//! What the tests share: a world at a start, and a script run on it.

#![allow(dead_code)]

use engine::prelude::*;
use reclaimer::{Bag, Event, RelicTuning, Tuning, World};

/// The default tuning, starting at `start`, with the tablet for its relic.
pub fn tuning(start: &str) -> Tuning {
    with_relic(start, "tablet")
}

/// The default tuning, starting at `start`, with a relic of `kind`.
pub fn with_relic(start: &str, kind: &str) -> Tuning {
    let tuning = Tuning::default();
    Tuning {
        start: start.to_string(),
        relic: RelicTuning {
            kind: kind.to_string(),
            ..tuning.relic
        },
        ..tuning
    }
}

/// The first bag rigged.
pub fn bag(world: &World) -> &Bag {
    world.bags.first().expect("a bag")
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

/// The fill of a gauge in the world's frame, its rect and its color, by its id
/// in `reclaimer::hud`, or `None` while the gauge is not drawn.
pub fn dial(world: &World, id: u32) -> Option<(Rect, Color)> {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list.tagged("dial")
        .find_map(|command| match (&command.op, command.tag) {
            (Op::Rect { rect, color }, Some(tag)) if tag.id == id => Some((*rect, *color)),
            _ => None,
        })
}

/// How many commands of the world's frame are tagged `kind`.
pub fn drawn(world: &World, kind: &str) -> usize {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list.tagged(kind).count()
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
    let sub = world
        .physics
        .body(world.sub.id)
        .expect("the sub's body")
        .pos;
    world.salvage[index].pos = sub + vec2(0.0, reclaimer::salvage::LIFT);
}

/// Moves the sub to `pos`, at rest.
pub fn put_sub(world: &mut World, pos: Vec2) {
    let (id, mass) = (world.sub.id, world.tuning.sub.mass);
    world.physics.remove(id);
    world.physics.add(id, reclaimer::sub::body(pos, mass));
}

/// Moves the diver to `pos`, at rest, into the water if it was not.
pub fn put_diver(world: &mut World, pos: Vec2) {
    let (id, mass) = (world.diver.id, world.tuning.diver.mass);
    world.physics.remove(id);
    world.physics.add(id, reclaimer::diver::body(pos, mass));
}

/// The diver's middle.
pub fn diver_pos(world: &World) -> Vec2 {
    world
        .physics
        .body(world.diver.id)
        .expect("the diver's body")
        .pos
}

/// Takes away every cell of silt.
pub fn clear_silt(world: &mut World) {
    for silt in world.silt.drain(..) {
        world.physics.remove(silt.id);
    }
}

/// Moves the relic's middle to `pos`, turned by `angle`, at rest.
pub fn put_relic(world: &mut World, pos: Vec2, angle: f32) {
    let spin_drag = world.tuning.relic.spin_drag;
    let body =
        reclaimer::relic::body(world.relic_form(), world.relic_kind(), pos, spin_drag).angle(angle);
    let id = world.relic.id;
    world.physics.remove(id);
    world.physics.add(id, body);
}

/// The relic's middle and velocity.
pub fn relic(world: &World) -> (Vec2, Vec2) {
    let body = world
        .physics
        .body(world.relic.id)
        .expect("the relic's body");
    (body.pos, body.vel)
}

/// The side of the relic an attach point is on: -1 left, 1 right or middle.
fn side(world: &World, point: usize) -> f32 {
    if world.relic_form().points[point].x < 0.0 {
        -1.0
    } else {
        1.0
    }
}

/// Rigs a bag to every attach point, the sub put beside each in turn, then
/// puts the sub back where it was.
pub fn rig_all(world: &mut World) {
    let home = world
        .physics
        .body(world.sub.id)
        .expect("the sub's body")
        .pos;
    for point in 0..world.relic_form().points.len() {
        let at = world.attach_point(point).expect("the point");
        put_sub(world, at + vec2(side(world, point) * 16.0, -20.0));
        let events = drive(world, "a wait:1");
        assert_eq!(events, [Event::Rigged { point }], "rigging point {point}");
    }
    put_sub(world, home);
}

/// Puts the sub beside bag `index`, on its outer side, and holds `button` for
/// `steps`.
pub fn work_bag(world: &mut World, index: usize, button: &str, steps: u32) {
    let bag = &world.bags[index];
    let pos = world.physics.body(bag.id).expect("the bag's body").pos;
    let side = side(world, bag.point);
    put_sub(world, pos + vec2(side * 18.0, 4.0));
    drive(world, &format!("{button}:{steps}"));
}
