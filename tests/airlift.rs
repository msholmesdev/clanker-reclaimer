//! Excavation: the silt over the relic, and the airlift that clears it, gently
//! next to the relic or it is scoured.

mod common;

use common::{dial, drive, hud_text, put_sub, tuning};
use engine::prelude::*;
use reclaimer::colors::HULL_LIGHT;
use reclaimer::hud;
use reclaimer::{Event, Work, World};

/// Takes away every cell of silt but those `keep` picks.
fn keep_silt(world: &mut World, keep: impl Fn(Rect) -> bool) {
    let gone: Vec<u32> = (world.silt.iter())
        .filter(|silt| !keep(silt.cell))
        .map(|silt| silt.id)
        .collect();
    for id in gone {
        world.physics.remove(id);
    }
    world.silt.retain(|silt| keep(silt.cell));
}

/// The cell of silt whose middle is at `x`, `y` in pixels.
fn cell_at(x: f32, y: f32) -> impl Fn(Rect) -> bool {
    move |cell: Rect| cell.center() == vec2(x, y)
}

#[test]
fn the_relic_lies_buried_and_no_bag_can_be_rigged_to_it() {
    let world = World::new(1, tuning("dive"));
    assert!(world.silt.len() > 10, "{} cells of silt", world.silt.len());
    let relic = world.relic_rect().expect("the relic");
    for silt in &world.silt {
        assert!(
            !silt.cell.overlaps(relic),
            "silt in the relic at {:?}",
            silt.cell
        );
        assert!(world.physics.body(silt.id).is_some());
    }
    for point in 0..2 {
        assert!(world.covered(point), "point {point} is bare");
        assert!(world.rig_point(point).is_none());
    }
    assert!(!holds(&world, "dug"));

    // The shaft's relic lies bare.
    let shaft = World::new(1, tuning("shaft"));
    assert!(!shaft.covered(0) && shaft.rig_point(0).is_some());
}

#[test]
fn held_the_airlift_builds_suction_and_clears_the_silt_it_reaches() {
    let mut world = World::new(1, tuning("dive"));
    // The top of the mound, over the relic but not next to it.
    let (x, y) = (244.0, 364.0);
    put_sub(&mut world, vec2(x, y - 13.0));
    let count = world.silt.len();
    let Some(Work::Airlift(index)) = world.work() else {
        panic!("the sub works {:?}", world.work());
    };
    assert_eq!(world.silt[index].cell.center(), vec2(x, y));
    assert!(!world.next_to_relic(world.silt[index].cell));
    let id = world.silt[index].id;
    assert!(hud_text(&world).contains(&"Z: AIRLIFT THE SILT".to_string()));

    let air = world.dive.air;
    drive(&mut world, "a:30");
    let ramp = world.tuning.airlift.ramp;
    assert!((world.airlift.suction - 30.0 * ramp * DT).abs() < 1e-4);
    assert!(world.dive.air < air - world.tuning.dive.breathe * 0.5);
    // Past gentle, away from the relic: three quarters of its bar, as caution.
    assert!(world.airlift.suction > world.tuning.airlift.gentle);
    assert_eq!(
        dial(&world, hud::SUCTION),
        Some((
            Rect::new(
                x - hud::SUCTION_BAR / 2.0,
                dial(&world, hud::SUCTION).expect("the bar").0.y,
                0.75 * hud::SUCTION_BAR,
                3.0
            ),
            HULL_LIGHT
        ))
    );

    let events = drive(&mut world, "a:45");
    assert_eq!(events, [Event::Cleared]);
    assert_eq!(world.silt.len(), count - 1);
    assert!(
        world.physics.body(id).is_none(),
        "the cleared silt is still a body"
    );
    assert_eq!(world.relic.condition, 100.0);

    // Let go, the suction falls away.
    drive(&mut world, "wait:20");
    assert_eq!(world.airlift.suction, 0.0);
}

#[test]
fn rushed_next_to_the_relic_the_airlift_scours_it() {
    let mut world = World::new(1, tuning("dive"));
    let (x, y) = (244.0, 372.0);
    keep_silt(&mut world, cell_at(x, y));
    assert!(world.next_to_relic(world.silt[0].cell));
    put_sub(&mut world, vec2(x, y - 13.0));
    drive(&mut world, "a:40");
    assert!(world.airlift.scouring);
    assert!(
        world.relic.condition < 100.0,
        "a full airlift left the relic whole"
    );
    assert!(hud_text(&world).contains(&"GENTLY: THE AIRLIFT SCOURS IT".to_string()));
}

#[test]
fn pulsed_next_to_the_relic_the_airlift_clears_it_whole() {
    let mut world = World::new(1, tuning("dive"));
    let (x, y) = (244.0, 372.0);
    keep_silt(&mut world, cell_at(x, y));
    put_sub(&mut world, vec2(x, y - 13.0));
    // A quarter second of suction stays under `gentle`.
    let events = drive(&mut world, &"a:15 wait:15 ".repeat(80));
    assert!(
        world.silt.is_empty(),
        "{} of the cell is left",
        world.silt[0].left
    );
    assert_eq!(events, [Event::Cleared]);
    assert_eq!(world.relic.condition, 100.0);
}

#[test]
fn cleared_the_relic_can_be_rigged() {
    let mut world = World::new(1, tuning("dive"));
    keep_silt(&mut world, |_| false);
    assert!((0..2).all(|point| !world.covered(point) && world.rig_point(point).is_some()));
    assert!(holds(&world, "dug"));
}

#[test]
fn every_cell_of_silt_is_drawn() {
    let world = World::new(1, tuning("dive"));
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("silt").count(), world.silt.len());
}
