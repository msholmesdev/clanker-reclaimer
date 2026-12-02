//! The sea's life, for show: schools of fish in open water by their depths,
//! which dart from the sub and keep out of rock; kelp on the tops of rock, away
//! from the dig, that leans from the sub; jellyfish in the deep; and none of it
//! changes the game.

mod common;

use common::{drawn, drive, play, put_sub, tuning};
use engine::prelude::*;
use reclaimer::life::{FISH, kind_at};
use reclaimer::{World, depth_of};

fn in_rock(world: &World, at: Vec2) -> bool {
    world
        .map
        .cell_at(at)
        .is_none_or(|cell| world.map.is_solid(cell))
}

#[test]
fn schools_of_fish_live_in_open_water_by_their_depths() {
    let world = World::new(1, tuning("dive"));
    let life = &world.life;
    let sizes = &world.tuning.life;
    assert_eq!(life.schools.len() as u32, sizes.schools);
    assert_eq!(life.fish.len() as u32, sizes.schools * sizes.school_size);
    for school in &life.schools {
        assert_eq!(school.kind, kind_at(depth_of(school.home.y)));
    }
    let kinds: Vec<u32> = life.schools.iter().map(|school| school.kind).collect();
    assert!(
        (0..FISH.len() as u32).all(|kind| kinds.contains(&kind)),
        "not every kind of fish lives in the room: {kinds:?}"
    );
    for (i, fish) in life.fish.iter().enumerate() {
        assert!(
            !in_rock(&world, fish.pos),
            "fish {i} starts in rock at {:?}",
            fish.pos
        );
    }
    // Another seed, other places.
    let other = World::new(2, tuning("dive"));
    assert_ne!(other.life.schools, world.life.schools);
}

#[test]
fn a_fish_darts_from_the_sub_and_then_settles() {
    let mut world = World::new(1, tuning("dive"));
    let fish = world.life.fish[0].pos;
    put_sub(&mut world, fish + vec2(-8.0, 0.0));
    // It starts 8 px off; a third of a second on, it is more than twice that.
    drive(&mut world, "wait:20");
    let fled = &world.life.fish[0];
    let sub = world.physics.body(world.sub.id).expect("the sub").pos;
    assert!(fled.startled > 0, "the fish is not startled");
    assert!(
        fled.pos.distance(sub) > 16.0,
        "the fish is {} px from the sub",
        fled.pos.distance(sub)
    );
    let cruise = world.tuning.life.cruise * reclaimer::PX_PER_M;
    assert!(
        fled.vel.length() > cruise,
        "it darts at {}",
        fled.vel.length()
    );

    // Left alone, a fish swims no faster than it cruises.
    let (calm, _) = play(tuning("dive"), "wait:600");
    for fish in &calm.life.fish {
        assert!(fish.startled == 0 && fish.vel.length() <= cruise + 0.01);
    }
}

#[test]
fn fish_keep_out_of_rock_while_the_sub_herds_them() {
    // The sub flies through the stripers over the overhang and sits among
    // them; no fish is in rock on any step.
    let mut world = World::new(1, tuning("dive"));
    let script = Script::parse_inline("down:200 right:300 down:40 wait:200").expect("a script");
    let mut events = Vec::new();
    for frame in 0..script.len() {
        world.step(&script.input_at(frame), &mut events);
        for (i, fish) in world.life.fish.iter().enumerate() {
            assert!(
                !in_rock(&world, fish.pos),
                "fish {i} is in rock at {:?} on step {frame}",
                fish.pos
            );
        }
    }
    assert!(
        world
            .life
            .fish
            .iter()
            .any(|fish| fish.startled > 0 || fish.vel.length() > 0.0)
    );
}

#[test]
fn kelp_grows_on_rock_away_from_the_dig_and_leans_from_the_sub() {
    let world = World::new(1, tuning("dive"));
    let kelp = &world.life.kelp;
    assert!(!kelp.is_empty());
    let relic = world.physics.body(world.relic.id).expect("the relic").pos;
    for stalk in kelp {
        assert!(
            in_rock(&world, stalk.foot + vec2(0.0, 1.0)),
            "kelp at {:?} is not on rock",
            stalk.foot
        );
        assert!(!in_rock(&world, stalk.foot - vec2(0.0, 1.0)));
        assert!(
            stalk.foot.distance(relic) > 30.0,
            "kelp at {:?} hides the relic",
            stalk.foot
        );
    }

    // With the sub just to its left, a stalk's tip is further right.
    let tip = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.tagged("kelp")
            .filter(|command| command.tag.is_some_and(|tag| tag.id == 0))
            .filter_map(|command| match &command.op {
                Op::Rect { rect, .. } => Some(rect.x),
                _ => None,
            })
            .last()
            .expect("kelp 0's tip")
    };
    let foot = kelp[0].foot;
    let mut far = World::new(1, tuning("dive"));
    put_sub(&mut far, foot + vec2(-120.0, -60.0));
    let mut near = World::new(1, tuning("dive"));
    put_sub(&mut near, foot + vec2(-14.0, -12.0));
    assert!(
        tip(&near) > tip(&far),
        "the kelp does not lean from the sub"
    );
}

#[test]
fn jellyfish_drift_and_glow_in_the_deep() {
    let world = World::new(1, tuning("dive"));
    assert_eq!(world.life.jellies.len() as u32, world.tuning.life.jellies);
    for jelly in &world.life.jellies {
        assert!(
            depth_of(jelly.home.y) > 30.0,
            "a jellyfish at {} m",
            depth_of(jelly.home.y)
        );
    }
    assert_eq!(drawn(&world, "jelly"), world.life.jellies.len());
    assert_eq!(drawn(&world, "jelly_glow"), world.life.jellies.len());
    assert!(drawn(&world, "fish") > 0 && drawn(&world, "kelp") > 0 && drawn(&world, "lure") > 0);
}

#[test]
fn the_sea_life_changes_nothing_of_the_game() {
    // The same dive with no fish, kelp or jellyfish ends the same.
    let mut lifeless = tuning("dive");
    lifeless.life.schools = 0;
    lifeless.life.kelp = 0.0;
    lifeless.life.jellies = 0;
    let script = "down:200 right:300 down:120 left:90 wait:60";
    let (with, with_events) = play(tuning("dive"), script);
    let (without, without_events) = play(lifeless, script);
    assert_eq!(with.physics, without.physics);
    assert_eq!(with.dive, without.dive);
    assert_eq!(with_events, without_events);
}
