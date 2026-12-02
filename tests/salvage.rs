//! Small salvage: placed by the seed on the map's places, worth more the deeper
//! it lies, and taken by touch into a hold of a few slots.

mod common;

use common::{drawn, drive, hud_text, salvage_on_sub, tuning};
use engine::prelude::*;
use reclaimer::salvage::{SPRITES, worth};
use reclaimer::{Event, Tuning, World};

#[test]
fn a_dive_lays_its_count_of_salvage_on_the_map_s_places() {
    let tuning = tuning("dive");
    let world = World::new(1, tuning.clone());
    let floor_of = |name| -> Vec<Vec2> {
        (world.map.spawns_of(name))
            .map(|cell| {
                let rect = world.map.cell_rect(cell);
                vec2(rect.center().x, rect.bottom())
            })
            .collect()
    };
    // Every crevice holds a piece, besides the count on the places.
    let crevices = floor_of("crevice");
    assert!(!crevices.is_empty(), "the room has a crevice");
    assert_eq!(
        world.salvage.len(),
        tuning.salvage.count as usize + crevices.len()
    );
    for crevice in &crevices {
        assert!(world.salvage.iter().any(|piece| piece.pos == *crevice));
    }
    let mut places = floor_of("salvage");
    assert!(
        places.len() > tuning.salvage.count as usize,
        "every place is always filled"
    );
    places.extend(crevices);
    for piece in &world.salvage {
        assert!(
            places.contains(&piece.pos),
            "salvage {} is at {:?}",
            piece.id,
            piece.pos
        );
        assert!(SPRITES.contains(&piece.kind.as_str()));
        let floor = world
            .map
            .cell_at(piece.pos + vec2(0.0, 1.0))
            .expect("a cell");
        assert!(
            world.map.is_solid(floor),
            "salvage {} lies on water",
            piece.id
        );
    }
    for (i, a) in world.salvage.iter().enumerate() {
        assert!(
            world.salvage[i + 1..].iter().all(|b| b.pos != a.pos),
            "two on one place"
        );
    }

    // The same seed lays the same; the seeds differ in what they lay.
    assert_eq!(World::new(1, tuning.clone()).salvage, world.salvage);
    let differ = (2..6).any(|seed| World::new(seed, tuning.clone()).salvage != world.salvage);
    assert!(differ, "five seeds lay the same salvage");
}

#[test]
fn salvage_is_worth_more_the_deeper_it_lies() {
    let salvage = Tuning::default().salvage;
    let deep = salvage.deep_bonus;
    assert_eq!(worth(30, 0.0, &salvage), 30);
    assert_eq!(worth(30, deep, &salvage), 60);
    assert_eq!(worth(30, 2.0 * deep, &salvage), 90);
    let world = World::new(1, tuning("dive"));
    for piece in &world.salvage {
        let kind = (salvage.kinds.iter())
            .find(|kind| kind.name == piece.kind)
            .expect("its kind");
        assert_eq!(piece.value, worth(kind.value, piece.depth(), &salvage));
    }
}

#[test]
fn the_sub_takes_salvage_it_touches_into_its_hold() {
    let mut world = World::new(1, tuning("dive"));
    salvage_on_sub(&mut world, 1);
    let piece = world.salvage[1].clone();
    let count = world.salvage.len();
    let events = drive(&mut world, "wait:2");
    assert_eq!(world.salvage.len(), count - 1);
    assert!(world.salvage.iter().all(|left| left.id != piece.id));
    let find = &world.dive.cargo[0];
    assert_eq!(
        (find.kind.as_str(), find.value),
        (piece.kind.as_str(), piece.value)
    );
    let collected = Event::Collected {
        kind: piece.kind,
        value: piece.value,
    };
    assert_eq!(events, [collected]);
    assert_eq!((drawn(&world, "held"), drawn(&world, "slot")), (1, 2));
}

#[test]
fn salvage_out_of_touch_stays() {
    let world = World::new(1, tuning("dive"));
    assert!(world.touching().is_none());
    let mut world = world;
    let events = drive(&mut world, "wait:60");
    assert!(events.is_empty(), "{events:?}");
    assert!(world.dive.cargo.is_empty());
}

#[test]
fn a_full_hold_leaves_the_salvage_where_it_lies() {
    let mut full = tuning("dive");
    full.dive.cargo = 1;
    let mut world = World::new(1, full);
    salvage_on_sub(&mut world, 0);
    salvage_on_sub(&mut world, 1);
    drive(&mut world, "wait:30");
    assert_eq!(world.dive.cargo.len(), 1);
    let crevices = world.map.spawns_of("crevice").count();
    assert_eq!(
        world.salvage.len(),
        world.tuning.salvage.count as usize + crevices - 1
    );
    assert!(world.hold_full() && world.touching().is_some());
    assert!(hud_text(&world).contains(&"THE HOLD IS FULL".to_string()));
}

#[test]
fn every_piece_is_drawn_and_named() {
    let world = World::new(1, tuning("dive"));
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("salvage").count(), world.salvage.len());
}
