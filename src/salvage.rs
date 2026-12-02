//! Small salvage: coins, jars and idols lying on ledges and the seabed. The sub
//! or the diver takes one by touching it, if the hold has a free slot. Each is
//! worth its kind's value, more the deeper it lies.
//!
//! The map's `salvage` spawns are where they may lie. A dive fills some of them,
//! chosen with the kind of each by the dive's RNG. Its `crevice` spawns, in
//! gaps too narrow for the sub, always hold the kind worth most.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::dive::Find;
use crate::{Event, SalvageTuning, World, depth_of};

/// How far from its floor point the middle of a piece is, in pixels.
pub const LIFT: f32 = 3.0;

/// Pixels between the sub's hull and a piece's middle at which it is taken.
pub const TOUCH: f32 = 4.0;

/// The kinds there is art for: a kind of the tuning is one of these.
pub const SPRITES: [&str; 3] = ["coins", "amphora", "idol"];

/// The sprite of a kind, if there is art for it.
pub fn sprite(kind: &str) -> Option<&'static str> {
    SPRITES.into_iter().find(|name| *name == kind)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Salvage {
    /// From `Ids`, for tags.
    pub id: u32,
    /// Its kind, which is also its sprite.
    pub kind: String,
    /// The floor point under its middle, in pixels.
    pub pos: Vec2,
    pub value: u32,
}

impl Salvage {
    /// Its middle, which the sub touches.
    pub fn middle(&self) -> Vec2 {
        self.pos - vec2(0.0, LIFT)
    }

    /// Meters.
    pub fn depth(&self) -> f32 {
        depth_of(self.pos.y)
    }
}

/// What a kind of value `base` is worth at a depth in meters.
pub fn worth(base: u32, depth: f32, tuning: &SalvageTuning) -> u32 {
    let bonus = 1.0 + depth.max(0.0) / tuning.deep_bonus;
    (base as f32 * bonus).round() as u32
}

/// The salvage of a dive: `tuning.count` of `places`, each a floor point, with a
/// kind each, drawn from `rng`.
pub fn place(
    places: &[Vec2],
    tuning: &SalvageTuning,
    rng: &mut Rng,
    ids: &mut Ids,
) -> Vec<Salvage> {
    let mut free = places.to_vec();
    let mut chosen = Vec::new();
    while chosen.len() < tuning.count as usize && !free.is_empty() && !tuning.kinds.is_empty() {
        let pos = free.remove(rng.index(free.len()));
        let kind = &tuning.kinds[rng.index(tuning.kinds.len())];
        chosen.push((pos, kind));
    }
    // In the map's order, so the list reads top to bottom.
    chosen.sort_by(|a, b| (a.0.y, a.0.x).partial_cmp(&(b.0.y, b.0.x)).expect("finite"));
    (chosen.into_iter())
        .map(|(pos, kind)| Salvage {
            id: ids.next_id(),
            kind: kind.name.clone(),
            pos,
            value: worth(kind.value, depth_of(pos.y), tuning),
        })
        .collect()
}

/// The salvage of the map's crevices: a piece in each, always, of the kind
/// worth most, since only the diver can reach it.
pub fn place_crevices(places: &[Vec2], tuning: &SalvageTuning, ids: &mut Ids) -> Vec<Salvage> {
    let Some(kind) = tuning.kinds.iter().max_by_key(|kind| kind.value) else {
        return Vec::new();
    };
    (places.iter())
        .map(|&pos| Salvage {
            id: ids.next_id(),
            kind: kind.name.clone(),
            pos,
            value: worth(kind.value, depth_of(pos.y), tuning),
        })
        .collect()
}

impl World {
    /// The salvage the diver, or else the sub, touches, if any.
    pub fn touching(&self) -> Option<&Salvage> {
        let (pos, radius) = self.player()?;
        (self.salvage.iter()).find(|piece| pos.distance(piece.middle()) <= radius + TOUCH)
    }

    /// Whether the hold is full.
    pub fn hold_full(&self) -> bool {
        self.dive.cargo.len() >= self.tuning.dive.cargo as usize
    }

    /// Takes what the sub touches into the hold, while it has room.
    pub(crate) fn collect(&mut self, events: &mut Vec<Event>) {
        if self.hold_full() {
            return;
        }
        let Some(id) = self.touching().map(|piece| piece.id) else {
            return;
        };
        let Some(at) = self.salvage.iter().position(|piece| piece.id == id) else {
            return;
        };
        let piece = self.salvage.remove(at);
        events.push(Event::Collected {
            kind: piece.kind.clone(),
            value: piece.value,
        });
        self.dive.cargo.push(Find {
            depth: piece.depth(),
            kind: piece.kind,
            value: piece.value,
        });
    }
}
