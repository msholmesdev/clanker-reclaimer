//! The relic's kinds: a form for each, the seed's pick, and a column that has
//! to be kept level.

mod common;

use common::{dial, drive, play, with_relic, work_bag};
use engine::prelude::*;
use reclaimer::colors::BAG;
use reclaimer::hud;
use reclaimer::relic::{FORMS, form, tilt};
use reclaimer::{Tuning, World};

#[test]
fn every_kind_has_a_form_and_its_sprite_is_drawn() {
    let tuning = Tuning::default();
    assert_eq!(tuning.relic.kinds.len(), FORMS.len());
    for kind in &tuning.relic.kinds {
        let form = form(&kind.name).expect("a form");
        assert!(!form.points.is_empty());
        let world = World::new(1, with_relic("dive", &kind.name));
        let mut list = DrawList::new();
        world.draw(&mut list);
        let drawn = list.tagged("relic").any(|command| match &command.op {
            Op::Sprite { name, .. } => *name == form.name,
            _ => false,
        });
        assert!(drawn, "the {} is not drawn by its sprite", kind.name);
        let body = world.physics.body(world.relic.id).expect("a body");
        assert_eq!(
            world.relic_rect(),
            Some(Rect::centered(body.pos, form.w, form.h))
        );
    }
}

#[test]
fn the_seed_picks_the_kind() {
    let tuning = Tuning::default();
    assert_eq!(tuning.relic.kind, "seed");
    let kinds: Vec<String> = (1..30)
        .map(|seed| World::new(seed, tuning.clone()).relic.kind)
        .collect();
    for kind in &tuning.relic.kinds {
        assert!(
            kinds.contains(&kind.name),
            "30 seeds never gave a {}",
            kind.name
        );
    }
    assert_eq!(
        World::new(7, tuning.clone()).relic.kind,
        World::new(7, tuning).relic.kind
    );
}

#[test]
fn a_column_tilted_past_what_it_bears_strains() {
    let mut world = World::new(1, with_relic("shaft", "column"));
    drive(&mut world, "a wait:1");
    assert_eq!(world.bags.len(), 1);
    work_bag(&mut world, 0, "a", 600);
    drive(&mut world, "wait:120");
    let angle = world.physics.body(world.relic.id).expect("a body").angle;
    let most = world.relic_kind().max_tilt.expect("a column's max tilt");
    assert!(
        tilt(angle) > most,
        "one bag on an end tilted the column {angle}"
    );
    assert!(world.relic.straining);
    assert!(world.relic.condition < 100.0, "the column did not strain");
    // Its level reads danger, the bubble run to the end the bag holds up.
    let (bubble, color) = dial(&world, hud::LEVEL).expect("a column's level");
    let (whole, _) = dial(&world, hud::CONDITION).expect("the condition");
    assert_eq!(color, BAG);
    let high = world.relic_form().points[world.bags[0].point].x.signum();
    let run = bubble.x + bubble.w / 2.0 - (whole.x + whole.w / 2.0);
    assert!(
        run * high > 0.0,
        "the bubble ran {run}, the high end is {high}"
    );
    assert!(whole.w < hud::STRIP, "the strain does not show");

    // A tablet bears any tilt.
    let mut world = World::new(1, with_relic("shaft", "tablet"));
    drive(&mut world, "a wait:1");
    work_bag(&mut world, 0, "a", 600);
    drive(&mut world, "wait:120");
    assert!(!world.relic.straining && world.relic.condition == 100.0);
    assert!(dial(&world, hud::LEVEL).is_none());
}

#[test]
fn the_payoff_names_the_kind() {
    let (world, _) = play(with_relic("dive", "vase"), "up:60 wait:30 start");
    let payoff = world.payoff.as_ref().expect("the dive ended");
    assert_eq!(payoff.lines[0].name, "VASE");
}
