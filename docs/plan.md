# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-11-30

**In hand: M1, the lift prototype.** Built and tested headless; not yet played by a person, so "fun for ten minutes" is not answered.

Done, each with a test:

- The room: 60 m of water, the relic on the seabed under an overhang, an open shaft on the left under the barge.
- The sub: thrust, drag and momentum, a top speed of thrust over drag, kept under the surface.
- The relic: a rigid body with a wet weight. A knock, a change of its velocity within one physics step, above `relic.fragile_above` costs condition.
- The bag: rigged with `a` near the relic, filled with `a` and vented with `b` near the bag. Its volume follows the pressure model, and air beyond its size spills.
- The HUD: sub and load depth, lift against weight, ascent rate, condition, and a hint of what the buttons do now.
- The end: the crane takes the relic at `crane.reach` meters; arriving faster than `crane.safe_rate` is a knock. The panel shows the condition and the time, and `start` dives again.
- M1's checks: an unvented lift runs away and arrives knocked (`tests/load.rs`); a pilot that vents to hold 0.6 m/s recovers the relic whole in 2:17 (`tests/careful_lift.rs`); 420 fuzz runs found no violation.

Next:

1. A person plays it with `cargo play` and tunes `tuning.toml`: the sub's feel, the fill and vent rates, how hard a knock is.
2. Whatever that play finds, then M2, the dive loop.

## Known wrong or missing

- **The rope cannot turn the relic.** The engine's `physics` has no force at a point, torque or joint, only `set_velocity`. The rope pulls on the relic's middle, so a relic tipped by the rock stays tipped under the bag, and the two attach points are only drawn. M3's uneven rigging needs the engine to add a force at a point, or a way to set spin.
- **The bag's body is its full size.** It is drawn smaller when it holds less, so a limp bag stops a few pixels short of rock.
- **The light is one ambient a frame**, by the depth of the middle of the screen, not a falloff down the screen.
- **No sound.** Audio direction is still open in `design.md`.
- **The bag and the barge are drawn in code**, as circles and rects, not sprites.
- `Cargo.toml` pins the engine's commit for CI; it was not checked that the pinned commit builds this game.
