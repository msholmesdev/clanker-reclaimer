# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-11-30

**M1, the lift prototype: built and tested headless; not yet played by a person**, so "fun for ten minutes" is still not answered.

**In hand: M2, the dive loop.** Its first pass is built and tested headless, and not yet played by a person either.

M2's own check, since `design.md` names none: a careful dive, lifting the relic and docking, ends with air and hull to spare and is paid for; a dive that stays too long loses its hold; and the dials press a careful dive without stopping it. Today the careful pilot (`tests/careful_lift.rs`) recovers the relic whole and docks in 2:19 with 50% of its air and 70% of its hull, and earns 750.

Done, each with a test:

- **Air** (`tests/dive.rs`): surface litres in the sub's tank. The crew breathes `dive.breathe`, thrust adds `dive.motor`, and every litre put in the lift bag comes out of the tank, so a wasteful fill and vent shortens the dive. Under `dive.low_air` of the tank the dial turns caution, then danger, and the hint says to head back. Empty ends the dive.
- **Hull rating**: deeper than `dive.rating` (55 m) the hull loses `dive.strain` points a second for each meter beyond; the room's seabed, the relic and the richest salvage are beyond it. Dashes in the hull's color mark the rating in the water. At nothing the dive ends.
- **Cargo and small salvage** (`tests/salvage.rs`): seven places in the map (`o`), five filled each dive by the seed, each a coin heap, amphora or idol worth its kind's value times `1 + depth / deep_bonus`. The sub takes a piece by touch while its three slots have room.
- **Surfacing**: `start` under the barge, within `dive.dock_depth` of the surface, ends the dive and sells the hold. The relic no longer ends anything: the crane takes it onto the barge and the dive goes on. A relic knocked to nothing breaks apart and its bag is lost with it.
- **Payoff screen**: how the dive ended, the relic (its condition, or LEFT or BROKEN), each find with its depth and value, the total, the bank, and the time, air and hull. Out of air or with the hull gone the sub is hauled up and its hold is lost, shown as LOST; a relic already on the barge is kept (the design's proposed failure penalty). The bank and the count of dives outlive the dive; `start` dives again from the next seed.
- The goals for `sim search` and `sim fuzz`: `collected`, `surfaced` and `surfaced_with_relic`, beside M1's. 300 fuzz runs from `dive` and 200 from `shaft` found no violation.

Next:

1. A person plays it with `cargo play` and tunes `tuning.toml`: the sub's feel, the fill and vent rates, how hard a knock is, and now the tank, the strain and what salvage is worth. The careful pilot is quicker than a person, so a first dive may run short of air.
2. Whatever that play finds, then M3, excavation and rigging depth.

## Known wrong or missing

- **The rope cannot turn the relic.** The engine's `physics` has no force at a point, torque or joint, only `set_velocity`. The rope pulls on the relic's middle, so a relic tipped by the rock stays tipped under the bag, and the two attach points are only drawn. M3's uneven rigging needs the engine to add a force at a point, or a way to set spin.
- **The bank buys nothing.** The hub, the market and upgrades are M5; until then the bank is only a score.
- **Hitting rock does not harm the hull**; only depth does.
- **Deep salvage is hard to see.** Below the sunlit band a piece shows only in the lamp, and its glint is dimmed by the dark with the rest. A glint drawn after the lights, or sonar (M4), would help.
- **The HUD covers the top right**: two panels, eight lines. Fine in this room, which is open on the left; a larger world may want it smaller.
- **The bag's body is its full size.** It is drawn smaller when it holds less, so a limp bag stops a few pixels short of rock.
- **The light is one ambient a frame**, by the depth of the middle of the screen, not a falloff down the screen.
- **No sound.** Audio direction is still open in `design.md`.
- **The bag and the barge are drawn in code**, as circles and rects, not sprites.
- `Cargo.toml` pins the engine's commit for CI; it was not checked that the pinned commit builds this game.
