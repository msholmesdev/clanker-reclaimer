# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-12-01

**M1, the lift prototype, and M2, the dive loop: built and tested headless; not yet played by a person**, so "fun for ten minutes" is still not answered.

**In hand: M3, excavation and rigging depth.** Its first pass is built and tested headless, and not yet played by a person either.

**An art pass on the HUD and the bags, 2026-12-01**, from a look at the frames of a whole dive: the HUD was two panels of text over a third of the screen, and the lift, the heart of the game, was read off a line of numbers. Now the HUD is gauges (`src/hud.rs`): the sub's dials are a panel 68 by 31 at the top right, and the load's gauges go with the relic, so the eye stays on the lift. The bags are a sprite of eight frames, an empty sleeve to full, picked by the litres a bag holds now, so a bag swells as it rises; it quivers as it fills, vents or spills, puffs of air run down the hose as it fills, and a slack rope hangs in a bight. Tested headless (`tests/world.rs`, `tests/load.rs`, `tests/relic.rs`, `tests/airlift.rs`, `tests/salvage.rs`); not yet seen by a person in the window.

**An art pass on the sub and the water, 2026-12-01.** The sub was a small orange pod and the water one dithered gradient whose light was one ambient a frame, with the lamp lighting the sky. Now the sub is a work submersible (a glass dome with its pilot, a sail and a beacon that blinks, a lamp, an arm, skids and a side thruster), its propeller turns while it moves and leaves a wake of bubbles. The sea (`src/sea.rs`) has a deeper sky, a swell with a crest of foam and a band of light under it, rays from the surface that sway and fade, the canyon's far walls behind at half the camera's speed, and snow in two layers, which in the deep shows only in the lamp. The light is the deep's ambient plus one sun light over the surface, so it falls off down the screen; the lamp is dim in the sun and full in the dark, and where it is strong its beam steps the open water lighter in three wedges, under the rock, the relic and the bags. Tested headless (`tests/sea.rs`) and seen in frames of a whole careful dive; not yet seen by a person in the window.

**Life in the sea, 2026-12-01** (`src/life.rs`, `[life]`). Six schools of six fish, minnows in the sunlit water, green stripers under them and lanterns with a glowing lure in the deep, loop round homes in open water; a fish the sub comes within 6 m of darts away, then rejoins its school, and fish swim round rock, so herded over the overhang they hide in its kelp. Kelp grows on the tops of rock shallower than 50 m and away from the dig, sways, and leans from the sub; the map scatters sea grass, anemones and sponges on rock; four jellyfish drift and glow in the deep. None of it is a body, and a test shows a dive with it and without it ends the same. Tested headless (`tests/life.rs`); not yet seen by a person in the window.

M3's own check, since `design.md` names none: a careful dive digs out each kind of relic, rigs it, lifts it level to the hook and has it winched aboard whole, and docks with air and hull to spare. Today the careful pilot (`tests/careful_lift.rs`) does so for all three, from the default room and seed 1:

| Relic | Aboard and docked | Air left | Hull left | Earned |
|---|---|---|---|---|
| tablet | 4:30 | 35% | 70% | 750 |
| column | 4:40 | 21% | 74% | 1150 |
| vase | 4:12 | 57% | 47% | 760 |

Each dive is in the design's 3 to 8 minutes. The pilot is quicker than a person and does not dither.

Done, each with a test:

- **Relic kinds** (`tests/relic.rs`): a tablet (two points, 120 kg), a column (two points on strops at its ends, 200 kg, strains while tilted past 0.35 rad) and a vase (one point at its neck, 30 kg, knocked by half the speed). The seed picks one, or `[relic] kind` names it. Each kind's numbers are the tuning's; its box, points and sprite are its `relic::FORMS` entry.
- **Excavation** (`tests/airlift.rs`): silt lies in the map's `s` cells over and beside the relic, fixed bodies a bag cannot be rigged through. Held, `a` builds the airlift's suction, which clears the nearest cell and spends air; next to the relic, suction above `gentle` scours it. Pulsed, it clears it whole.
- **Multiple bags** (`tests/load.rs`): the sub carries `bag.count` bags, one an attach point. The ropes pull on the points and turn the relic: one bag on one end of the tablet stands it on a corner; two filled evenly lift it level. `a` and `b` work the bag nearest the sub.
- **Staged lifts with the crane** (`tests/crane.rs`): the hook hangs at `crane.cable` (25 m) under the jib. The bags bring the relic to it; `a` at the hook with the relic within `hook_reach` hooks it, the bags come back aboard, and the winch, coming up to speed over two seconds, takes it up at `winch` and swings it aboard. A bag that breaks the surface tips and loses its air (`Broached`), so an unvented lift falls back and is knocked on the seabed.
- What `a` works on is one function, `World::work`: silt the sub all but touches first, then the nearest of a bag, a bare attach point, the hook and silt in the airlift's reach. The hint says which.
- HUD: a bar of suction over the sub, notched at `gentle`; beside the relic the lift against its weight, its rate, its condition, and a level for a kind that must be kept level; the hint reads `ON THE HOOK` once it is hooked. The payoff names the kind.
- Goals for `sim search` and `sim fuzz`: `dug` and `hooked` beside the others. Fuzz from `dive` (150 runs each kind) and long runs from `shaft` (60 runs of 4000 frames each kind) found no violation; `sim check` of the careful column's replay passes determinism, restore and the per-step checks.

Next:

1. A person plays it with `cargo play` and tunes `tuning.toml`. Questions to answer: do the load's gauges, which have no words on them, read without being told what they are; is digging fun or a chore (the mound is 16 to 20 cells; `airlift.clear`, `gentle`, `ramp`); can a person keep the column level alone, since one sub works one bag at a time; is the hold at the hook too fiddly (`crane.cable`, `hook_reach`); and the air, now a 4200-litre tank.
2. Whatever that play finds. The lift has to be fun for the diver's act too, where lifts are small and shallow, so the play should try a light relic lifted from shallow water as well.
3. M4, the diver (`design.md`, "Diver"). The arc changed on 2026-12-01: a game now starts with a boat and a diver and no sub, the sub is the first big purchase, and the boat sails a top-down chart of sites (`design.md`, "The arc of a game", "The chart and its sites"). M1 to M3 stand as the sub's half. A first pass of M4, in two parts:
   - From the boat: a shallow site of its own (a map and a scenario), `src/diver.rs` and `[diver]`, a diver sprite, the diver's air in the HUD's dials, the ladder, the boat's hose for filling bags, the diver's verbs in `World::work`, `tests/diver.rs`, and a careful diver who digs out and lifts a small relic alone.
   - From the sub: `start` to lock out and in, the lockout's cost in air, a gap in `assets/room.map` with salvage only the diver can reach, and the careful pilot fanning silt by the relic as the diver.
4. M5, the chart; M6, the hub and the first act; M7, world generation; M8, outposts and crew.

## Known wrong or missing

- **The relic's spin is set by taking its body out and putting it back**, since the engine's `physics` sets only velocities. It works, and is deterministic and restores, but the body loses rapier's contact state each time the ropes turn it. A `set_spin` in the engine would end it; the engine is read-only here.
- **The crane's cable pulls on the relic's middle**, so a hooked relic hangs at whatever angle it had and turns only by its knocks. Fine for now: the strain of a tilt is not counted against a hooked column's middle-hung swing beyond its own `max_tilt`.
- **The pilot, not the game, decides the order of a dig.** A person can dig any way; nothing tells them which cells matter but the hint at a covered point.
- **Rigging is a bag a point, straight up.** No cradles or chains yet, and no re-rig to a shelf: the design's staging with a shelf waits for a world deep enough to need it.
- **The bank buys nothing.** The hub, the market and upgrades are M6; until then the bank is only a score.
- **The game starts in the sub**, and the arc wants it to start with a boat and a diver. That changes with M4 to M6; until then `dive`, `shaft` and `drop` stay the sub's scenarios.
- **Hitting rock does not harm the hull**; only depth does.
- **Deep salvage and silt are hard to see.** Below the sunlit band they show only in the lamp. A glint drawn after the lights, or sonar (M7), would help.
- **The HUD's gauges have no numbers but the depth.** The lift in kilograms, the rate in meters a second, the tilt in degrees and the bags left aboard are no longer written anywhere; `World::readout` still has them. The load's gauges may cover what is beside the relic, and go to its left only at the canvas's right edge.
- **A bag's body is its full size.** It is drawn smaller when it holds less, so a limp bag stops a few pixels short of rock.
- **The lamp's beam is not shadowed.** Its wedges are drawn under the rock, so they never light it, but a wedge goes on past a wall into the water beyond it; the lamp's light itself is shadowed.
- **No sound.** Audio direction is still open in `design.md`.
- **The barge, the crane and the hook are drawn in code**, as rects and lines, not sprites. The art is otherwise thin too: the rock is one tile and the relics go grey in the deep light.
- `Cargo.toml` pins the engine's commit for CI; it was not checked that the pinned commit builds this game.
