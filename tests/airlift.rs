//! Excavation: the silt over the relic, and the airlift that clears it, gently
//! next to the relic or it is scoured.

mod common;

use common::{dial, drive, hud_text, put_sub, tuning};
use engine::prelude::*;
use reclaimer::airlift::{share, silt_frame, sunk};
use reclaimer::colors::{HULL_LIGHT, STONE_LIGHT};
use reclaimer::hud;
use reclaimer::{Event, PX_PER_M, Work, World};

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
    assert!(events.contains(&Event::Cleared), "{events:?}");
    assert_eq!(world.silt.len(), count - events.len());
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
    // Chips of stone fly off it.
    assert!(
        (world.bursts.iter()).any(|burst| burst.emitter.color == STONE_LIGHT),
        "no chips off the scoured relic"
    );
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

/// The index of the cell of silt whose middle is at `x`, `y`.
fn index_at(world: &World, x: f32, y: f32) -> usize {
    (world.silt.iter())
        .position(|silt| silt.cell.center() == vec2(x, y))
        .unwrap_or_else(|| panic!("no silt at {x}, {y}"))
}

#[test]
fn the_airlift_draws_off_the_silt_round_its_nozzle_less_farther_out() {
    let mut world = World::new(1, tuning("dive"));
    // The top of the mound: the cell beside it, the one under it, and one far off.
    let (x, y) = (244.0, 364.0);
    put_sub(&mut world, vec2(x, y - 13.0));
    let bite = world.tuning.airlift.bite * PX_PER_M;
    assert_eq!(share(0.0, bite), 1.0);
    assert!(share(8.0, bite) > share(8.0 * 2f32.sqrt(), bite));
    assert_eq!(share(bite, bite), 0.0);

    drive(&mut world, "a:40");
    let left = |world: &World, x, y| world.silt[index_at(world, x, y)].left;
    let (nozzle, beside, corner, far) = (
        left(&world, x, y),
        left(&world, x + 8.0, y),
        left(&world, x + 16.0, y + 8.0),
        left(&world, 220.0, 388.0),
    );
    assert!(nozzle < beside, "{nozzle} at the nozzle, {beside} beside it");
    assert!(beside < 1.0, "the cell beside the nozzle is untouched");
    assert!(beside < corner, "{beside} beside, {corner} a cell farther");
    assert_eq!(far, 1.0, "the airlift drew silt from past its bite");
}

#[test]
fn from_a_cell_out_the_airlift_draws_the_silt_touching_the_relic_without_scouring() {
    let mut world = World::new(1, tuning("dive"));
    // A cell over the relic, touching it, and the cell over that.
    let (x, y) = (244.0, 372.0);
    keep_silt(&mut world, |cell| cell_at(x, y)(cell) || cell_at(x, y - 8.0)(cell));
    let touching = world.silt[index_at(&world, x, y)].cell;
    assert!(world.next_to_relic(touching));
    assert!(!world.next_to_relic(world.silt[index_at(&world, x, y - 8.0)].cell));
    put_sub(&mut world, vec2(x, y - 21.0));
    assert_eq!(world.work(), Some(Work::Airlift(index_at(&world, x, y - 8.0))));

    // Held at full on the cell out, its pull on the touching cell stays gentle.
    drive(&mut world, "a:45");
    assert_eq!(world.airlift.suction, 1.0);
    assert!(!world.airlift.scouring);
    assert_eq!(world.relic.condition, 100.0);
    let left = world.silt[index_at(&world, x, y)].left;
    assert!(left < 0.9, "{left} of the touching cell is left");
}

#[test]
fn the_silt_is_drawn_as_a_mound_rounded_where_it_is_open() {
    let world = World::new(1, tuning("dive"));
    let frame = |x, y| silt_frame(&world, &world.silt[index_at(&world, x, y)]);
    // The crest, its left and right ends, and a cell buried under it.
    assert_eq!(frame(244.0, 364.0), 1);
    assert_eq!(frame(236.0, 364.0), 2);
    assert_eq!(frame(252.0, 364.0), 3);
    assert_eq!(frame(244.0, 372.0), 0);
}

#[test]
fn a_cell_of_silt_sinks_as_it_is_drawn_off() {
    let mut world = World::new(1, tuning("dive"));
    let index = index_at(&world, 244.0, 364.0);
    let stretch = |world: &World| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        let id = world.silt[index].id;
        (list.tagged("silt"))
            .filter(|command| command.tag.is_some_and(|tag| tag.id == id))
            .find_map(|command| match command.op {
                Op::Sprite { stretch, pos, .. } => Some((stretch, pos)),
                _ => None,
            })
            .expect("the cell is drawn")
    };
    let cell = world.silt[index].cell;
    assert_eq!(stretch(&world), ((0, 0), vec2(cell.x, cell.y + cell.h)));
    world.silt[index].left = 0.5;
    assert_eq!(sunk(&world.silt[index]), 3);
    assert_eq!(stretch(&world).0, (0, -3));
    // Nearly gone, a row of it is left till it goes.
    world.silt[index].left = 0.01;
    assert_eq!(stretch(&world).0, (0, -6));
}

#[test]
fn at_work_the_airlift_draws_its_hose_its_nozzle_the_silt_it_draws_and_a_light() {
    let mut world = World::new(1, tuning("dive"));
    put_sub(&mut world, vec2(244.0, 351.0));
    let count = |world: &World, kind| {
        let mut list = DrawList::new();
        world.draw(&mut list);
        list.tagged(kind).count()
    };
    for kind in ["airlift", "nozzle", "grain", "hose_silt", "work_light"] {
        assert_eq!(count(&world, kind), 0, "{kind} with the airlift off");
    }
    drive(&mut world, "a:30");
    for kind in ["airlift", "nozzle", "grain", "hose_silt", "work_light"] {
        assert!(count(&world, kind) > 0, "no {kind} while the airlift sucks");
    }
    // Grains come from the cells round the nozzle too, not only its own.
    let mut list = DrawList::new();
    world.draw(&mut list);
    let cells: std::collections::BTreeSet<u32> = (list.tagged("grain"))
        .filter_map(|command| command.tag.map(|tag| tag.id / 5))
        .collect();
    assert!(cells.len() > 1, "grains from {} cell", cells.len());
}
