# Plan and status

The milestones are in `design.md`. This is where the work stands.

## Status, 2026-12-02

**A controls' panel, 2026-12-02**, at the user's word that nothing told them how to swap to the diver. The panel (`hud::controls`, `World::help`) lists each key and what it does, for the sub and its diver or, on the reef, the diver alone. It is up at the first dive, and comes back on a press of `start` where `start` does nothing else; any button closes it and still does what it does, so `start` with the sub still both closes it and locks out. The hint now reads `ENTER: LOCK OUT THE DIVER` when the sub is still and away from the barge, behind `TOO FAR FROM THE BAGS`, and `ENTER: CONTROLS` when it has nothing else to say. Tested headless (`tests/world.rs`).

**Digging reworked, 2026-12-02**, at the user's word that it was a chore and plain to look at. The careful pilot spent 55 s of a 4:30 dive pulsing the airlift cell by cell, because the gentle zone (`airlift.near`, 1.5 m) took in 13 of the tablet's 16 cells; the silt was flat grey squares and the airlift a line.

- **The pull** (`src/airlift.rs`): the airlift draws silt off the cell its nozzle is on and every cell within `airlift.bite` (2.5 m), all of its pull there and less out to none, so holding it over the mound eats a swath and a parked sub clears every cell in reach without moving. `clear` is 2 cells a second. Scouring is by the pull a cell next to the relic feels, so from a cell out (0.47 of the pull) the touching layer can be drawn off at full suction without harm; only silt the nozzle is on that touches the relic needs pulsing. `near` is 0.8 m: the touching layer only, the row over the relic and the cells beside it. The diver's fanning stirs the cells round its hand the same way (`diver.fan_bite`, 1.8 m), at 0.5 cells a second.
- **The look**: silt is a five-frame sprite from its foot (buried, surface, rounded left, right, and both), picked by what is open round it (`airlift::silt_frame`), and a surface cell sinks a row each seventh drawn off (`airlift::sunk`, by `.stretch`). The airlift is a sagging hose from the sub's arm to a nozzle on the silt, with lumps of silt going up it, grains drawn into the nozzle from every cell it pulls, a work light on the dig, a discharge puffing from the stern, and a cell that goes leaves a cloud of murk. Scouring throws chips of stone. Fanning swirls grains up off the cells stirred.
- **The careful pilot** digs as a person would: parked, it holds the airlift on whatever cell of the dig is in reach, pulsing only on silt touching the relic, and flies only when nothing is in reach. The tablet's dig is 17 s, from 55.
- **The tank** is 3800 litres, from 4200: the shorter dig saved about 500, and the vase came home with 63%, past the "no pressure" bound.

| Relic | Sub: aboard and docked | Air left | Hull left | Earned | Diver alone: aboard |
|---|---|---|---|---|---|
| tablet | 3:52 | 35% | 75% | 660 | 2:00 |
| column | 4:07 | 19% | 76% | 1150 | 2:36 |
| vase | 3:37 | 59% | 51% | 760 | 1:21 |

The tablet's earnings fell from 750 for salvage the quicker route passes; the relic is paid whole. Tested headless (`tests/airlift.rs`, `tests/diver.rs`) and seen in close frames of the careful dives; not yet played by a person.

## Status, 2026-12-01

**M1, the lift prototype, and M2, the dive loop: built and tested headless; not yet played by a person**, so "fun for ten minutes" is still not answered.

**M3, excavation and rigging depth: its first pass built and tested headless**, and not yet played by a person either.

**In hand: M4, the diver, 2026-12-01.** Its first pass is built and tested headless, before a person played M3, at the user's call. Not yet played by a person.

- **The diver** (`src/diver.rs`, `[diver]`, `tests/diver.rs`): a circle body of radius 3 that swims at 3 m/s, quicker to start and stop than the sub. Its own tank of 1200 surface litres, breathed at 2.5 litres a second times the pressure, so it lasts about 2.7 minutes at 20 m; fanning costs 2 litres a second more. Deeper than 35 m it strains, 2 points a second a meter over, and at nothing it blacks out (`Ending::Blackout`). Its tank fills at the boat's ladder, at its bow (`diver::LADDER`, within 8 px either side). It fills a bag only within 30 m of the boat's hose reel (`diver::REEL`, on the `boat` sprite's deck), at 10 litres a second at depth, from the compressor, not a tank. It fans silt at 0.35 cells a second and never scours. `World::player` is whoever the arrows move: `work`, salvage, the camera and the fish all go by it.
- **From the boat** (`start = "reef"`, `assets/reef.map`): no sub, the diver at the ladder, two bags. The reef's relic lies on a flat at 21 m near under the hook, which hangs at 9 m by the map's `H` (`World::hook_depth`). A plateau on the right, its far end past the hose's reach, has a crevice. `start` at the ladder climbs aboard and ends the dive.
- **From the sub**: `start` with the sub under 0.5 m/s and away from the barge floods the lockout, costing the sub 60 litres times the pressure, and the diver comes out under, behind or over it. `start` at the hatch locks it back in and fills its tank from the sub's. While it is out the sub drifts to a stop and its pilot breathes nothing from it. A crevice a cell high runs into the room's overhang at 30 m with an idol at its end, which the sub cannot reach.
- **The art** (`assets/art.sprites`, drawn in a session of its own and merged): a `diver` of three frames, two kicks and upright, flipped by the way it faces; a `boat` drawn at the barge's left on the surface in place of the barge drawn in code, its jib ending at the crane's `PULLEY`, its ladder at the bow and its compressor's reel on deck, which `diver::LADDER` and `diver::REEL` sit on; and the dials' icons for the diver's tank and the diver, frames 2 and 3.
- **The hook no longer steals the vent**: in `work`, the hook ranks behind any bag or point in reach until the relic is near enough to hook. Before, a diver working bags over the hook could not vent them.
- **The HUD**: the dials grow a row a bar, the diver's air and what it can bear while it is out (dial ids `DIVER_AIR`, `DIVER_HEALTH`), and the depth is the player's. New hints: fan, the hose that does not reach, lock in, the diver straining, the diver's air low, climb aboard.
- **M4's check from the boat** (`tests/careful_diver.rs`): a careful diver alone, from the reef at seed 1, fans the mound, rigs, fills the bags down the hose, goes up to the ladder to refill when low, lifts slow and level to the hook, hooks the relic as it comes and climbs aboard:

| Relic | Aboard, the dive ended | Earned |
|---|---|---|
| vase | 1:29 | 700 |
| tablet | 2:27 | 600 |
| column | 3:07 | 1000 |

  The pilot's lessons are the game's: the diver's body shoves the bags, which drag the relic, so it rises over them and works them from just above; the shallow lift is twitchy, so it hooks the relic as it rises past the hook, not after it stops.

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

1. A person plays it with `cargo play` and tunes `tuning.toml`. Questions to answer: do the load's gauges, which have no words on them, read without being told what they are; is digging fun now (`airlift.bite`, `clear`, `near`, `gentle`, `ramp`): does the swath feel good, is pulsing the touching layer a skill or still a chore, and is drawing it off from a cell out found without being told; can a person keep the column level alone, since one sub works one bag at a time; is the hold at the hook too fiddly (`crane.cable`, `hook_reach`); and the air, now a 3800-litre tank.
   Play the diver too, `cargo play` with `start = "reef"` in `tuning.toml`: is swimming at 3 m/s too slow; is the tank (2.7 minutes at 20 m) too short or too long; is the reef's lift fun or only twitchy; does the hose's reach read without a gauge; is waiting for the sub to come to rest before locking out (about 2.5 s of coasting) a chore.
2. Whatever that play finds. The arc changed on 2026-12-01: a game now starts with a boat and a diver and no sub, the sub is the first big purchase, and the boat sails a top-down chart of sites (`design.md`, "The arc of a game", "The chart and its sites"). M1 to M3 stand as the sub's half.
3. M5, the chart; M6, the hub and the first act; M7, world generation; M8, outposts and crew.

## Known wrong or missing

- **The relic's spin is set by taking its body out and putting it back**, since the engine's `physics` sets only velocities. It works, and is deterministic and restores, but the body loses rapier's contact state each time the ropes turn it. A `set_spin` in the engine would end it; the engine is read-only here.
- **The crane's cable pulls on the relic's middle**, so a hooked relic hangs at whatever angle it had and turns only by its knocks. Fine for now: the strain of a tilt is not counted against a hooked column's middle-hung swing beyond its own `max_tilt`.
- **The pilot, not the game, decides the order of a dig.** A person can dig any way; nothing tells them which cells matter but the hint at a covered point.
- **Rigging is a bag a point, straight up.** No cradles or chains yet, and no re-rig to a shelf: the design's staging with a shelf waits for a world deep enough to need it.
- **The bank buys nothing.** The hub, the market and upgrades are M6; until then the bank is only a score.
- **The game starts in the sub**, and the arc wants it to start with a boat and a diver. That changes with M6; until then `start = "dive"` is the default and `reef` is the diver's site, a start of its own.
- **The room's relic lies past the diver's limit** (60 m against 35 m), so the diver cannot fan by it from the sub; its jobs in the room are the crevice and the hook. The design's "fan silt by hand without scouring the relic" from the sub waits for a site whose relic is shallower than the limit.
- **The diver carries no bag of its own from the sub**: with a sub, the sub's two bags are the bags, and the diver can rig and fill them only within the hose's reach, which the room's relic is not.
- **The payoff shows the hull at 100% with no sub.**
- **The diver collides with bags and the relic and shoves them.** True to the water, but a careless swimmer can drag a lift off the hook's line; play will say if it is fun or a nuisance.
- **Hitting rock does not harm the hull**; only depth does.
- **The pull's share a cell out, 0.47, sits just under `gentle`, 0.5.** Drawing the touching layer off from a cell out depends on it: a longer `bite` or a lower `gentle` makes it scour.
- **A cell is drawn sunk but its body stays whole** till it goes, so the sub and bags meet the silt a few pixels above where it is drawn.
- **When the cell out goes, the nozzle moves onto the touching cell at full suction**, and a player still holding scours it. Meant as the moment to ease off; play will say if it reads.
- **Deep salvage and silt are hard to see.** Below the sunlit band they show only in the lamp, though the airlift's work light now lights the dig. A glint drawn after the lights, or sonar (M7), would help.
- **The HUD's gauges have no numbers but the depth.** The lift in kilograms, the rate in meters a second, the tilt in degrees and the bags left aboard are no longer written anywhere; `World::readout` still has them. The load's gauges may cover what is beside the relic, and go to its left only at the canvas's right edge.
- **A bag's body is its full size.** It is drawn smaller when it holds less, so a limp bag stops a few pixels short of rock.
- **The lamp's beam is not shadowed.** Its wedges are drawn under the rock, so they never light it, but a wedge goes on past a wall into the water beyond it; the lamp's light itself is shadowed.
- **No sound.** Audio direction is still open in `design.md`.
- **The barge, the crane and the hook are drawn in code**, as rects and lines, not sprites. The art is otherwise thin too: the rock is one tile and the relics go grey in the deep light.
- `Cargo.toml` pins the engine's commit for CI; it was not checked that the pinned commit builds this game.
