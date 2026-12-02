# Submarine Salvage Game: Design Direction

Working title: Reclaimer · Status: pre-prototype · Last updated: 2026-12-01

## Pitch

A 2D side-view, non-combat underwater archaeology game. You pilot a small submarine by hand from an island hub, find relics on the seabed, and get them out of the water using air: clearing sediment with an airlift, rigging lift bags, and controlling the ascent to a surface crane. Recovered relics pay for better salvage gear, fill a museum, and reveal what happened down there.

Inspirations:

- **Subnautica:** the dread of being far from safety, depth as progression.
- **Dave the Diver:** each dive is a short run with a payoff screen (ocean side only).
- **Spelunky / Dead Cells:** handcrafted chunks, shuffled within rules.
- **FTL:** a vessel made of rooms and modules.

## Pillars

1. **Salvage is the skill.** The dig (excavate, rig, lift) is the test of player skill. It takes the place combat would have.
2. **The sub is home.** The player leaves it only as its diver, on a short leash of air and depth, and the sub is always the way out. Nothing explores on the player's behalf. Discovery and danger are hands-on. (Amended 2026-12-01; it was "the player is always in the sub".)
3. **Deeper is the progression.** Depth means harder, darker and more valuable. Upgrades unlock depth bands; there are no explicit locks.
4. **The environment is the danger.** Pressure, darkness, currents, collapses and running out of air. Creatures are hazards to avoid, never enemies to fight.
5. **Small scope, layered.** Each system has to be fun by itself before the next one is added.

## Core loops

**Dive loop** (target 3 to 8 minutes per dive)

1. Prepare at the island hub: buy, upgrade, pick up bounties.
2. Dive and explore.
3. Gather small salvage and resources; attempt a dig if one is found.
4. Decide when to turn back (air, power, hull, cargo).
5. Surface to a payoff screen: what was recovered, what it earned, what is now affordable.

**Dig loop** (the big moments)

1. **Find:** sonar anomaly, or a clue from a previous relic.
2. **Excavate:** clear sediment with the airlift. Rushing damages fragile relics.
3. **Rig:** attach lift bags (and later cradles or chains) to attach points on the object.
4. **Lift:** add air, then vent on the way up to control the ascent past overhangs and currents.
5. **Recover:** hand off to the surface crane. The crane has limited reach, so deep finds need staged lifts: raise to a shelf, re-rig, lift again.

Small salvage should be quick. Elaborate lifts are reserved for a few major relics per depth band.

## Systems

### Submarine

- **Movement:** momentum and drift, not instant stops. It should feel physical.
- **Light:** headlights light a cone; the rest is dark below the sunlit band. Sonar pings briefly reveal terrain.
- **Constraints:** air/power, hull depth rating, cargo space. These three dials create the "one more or head back" decision.
- **Modular hull:** the sub has module slots. Larger hull classes have more slots. Upgrading, customizing and (later) crewing the sub are one system.
- **Upgrades change what you can do,** not only stats. Examples: bigger air tanks, compressor, extra manipulator arm, stronger cable, sturdier airlift, drone for tight caves, decoy flare for territorial creatures.

### Diver

The sub has a lockout chamber, and its pilot can leave it as a diver. The diver goes where the sub cannot and does fine work by hand, but has no hull, little air and a shallow limit, so the sub stays the base, the heavy tool and the way home. If the diver could do everything the sub does, the sub would only be a taxi, so the two split the work:

| The diver can | The diver cannot |
|---|---|
| Fit into crevices and caves too narrow for the sub: salvage in gaps, a relic in a cave | Run the airlift; that is the sub's heavy tool |
| Fan silt by hand: slow and costs the diver's air, but never scours the relic | Carry more than one bag, or put much air in one |
| Rig an attach point and hook the crane by hand | Go deeper than its own limit, well short of the sub's hull rating |

- **Air:** the diver has its own tank, in surface litres like the rest. Breathing costs `breath × P(depth)`, so a tank lasts half as long at 10 m as at the surface. Every number is air, not oxygen: the diver breathes air.
- **The lockout:** flooding the chamber at depth to let the diver out costs the sub `chamber × P(depth)` litres, so leaving the sub deep is dear and where to park it is a choice.
- **Refill:** the diver's tank is filled from the sub's when it locks back in. Every breath the diver takes is air not put in a bag: the "one more or head back" decision with a second dial.
- **Depth:** below `diver.limit` the diver strains as the hull does past its rating.
- **The parked sub** holds station and drifts slowly; currents (M4) make leaving it a risk.
- **Feel:** a small circle body, quicker to start and stop than the sub and slower at top speed, kicking its fins and trailing bubbles from its regulator. Fish dart from the diver as they do from the sub, and it can hide in the kelp. The camera follows the diver, with an arrow to the sub while the sub is off the screen.
- **Controls:** `start` with the sub slow and away from the barge locks the diver out; `start` with the diver at the sub's hatch locks it back in. Out, the arrows swim, and `a` and `b` work what is nearest the diver: `a` fans silt, rigs a carried bag or hooks the crane.
- **Failure:** as the sub's. The diver's air or the diver's strain running out ends the dive and loses the hold.
- **Later:** decompression stops, a tether that reels the diver home, and the lockout as a module of the modular hull (M5) are out of the first pass.

### Salvage physics

Keep the simulation small and predictable. Failures must read as the player's mistake, never as a glitch.

- **Pressure:** `P(depth) = 1 + depth_m / 10` (in atmospheres).
- **Lift bag:** holds an amount of air `n` (measured in surface litres). Volume at depth is `V = min(n / P, V_max)`. Air beyond `V_max` spills out of the bag.
- **Lift:** roughly 1 kg of lift per litre of bag volume.
- **Net force:** `lift - wet_weight - drag`.
- **Consequence:** as a bag rises, pressure drops, the air expands, and lift grows. An unvented lift accelerates until the bag is full. The player vents air to hold a safe ascent rate.
- **Bag sizing is a choice:** a bag sized close to the object's weight caps its own lift; an oversized bag gets the object moving sooner at depth but runs away harder.
- **Rigging:** objects are rigid bodies with attach points. Uneven rigging tilts and swings the object.
- **Fragility:** impacts above a threshold reduce a relic's condition. Condition affects value and museum quality.
- **Readouts:** always show depth, lift versus weight, and ascent rate. This is a readable puzzle, not a simulator.

Use an existing 2D rigid-body engine for collisions and joints; apply the buoyancy forces above as custom forces.

Relic variety comes from shape and constraint: a long column that must stay level, a vase that tolerates no impact, a chest wedged under rock, an object in a cave too narrow for a full bag.

### World generation

- The ocean is divided into **depth bands**. Starting proposal:

| Band | Character | Introduces |
|---|---|---|
| Sunlit reef | Bright, safe, tutorial | Basic salvage, small lifts |
| Twilight | Dim, first real darkness | Sonar reliance, currents |
| Midnight | Dark, high pressure | Staged lifts, vents |
| Trench | Hostile, narrow | Collapses, the largest relics |

- Each band is built from **handcrafted sections** laid out semi-randomly.
- The generator works to a **budget per band**, not pure chance. Each band is guaranteed a fixed set of contents (for example: N resource deposits, one wreck, one major relic site, one outpost site, one hazard room). Randomness decides which sections hold them and where the sections go. No seed should be notably good or bad.
- **Landmarks** (a giant skeleton, a sunken lighthouse) are guaranteed, to help orientation.
- Assumption: the world is generated once per save file and persists, so outposts and discovered sites stay put. Small resources may respawn.
- Every band must introduce something new: a creature, a resource, a hazard. This guards against a mid-game grind.

### Hazards (no combat)

Pressure beyond hull rating, darkness, currents, thermal vents, collapsing structures, entanglement, low air. Territorial creatures guard some sites and are handled by avoidance, timing, light, noise or tools such as a decoy flare.

### Island hub

Menus only; no walking around. Click a building to open it.

- **Shipyard:** hull classes, modules, gear.
- **Market / collector:** sell salvage and resources.
- **Museum:** restored relics go on display. This is the long-term progress record and the main way the story is told.
- **Bounty board:** character requests ("bring me three glowing urchins") that point the player at new areas.

A few named characters with short dialogue give the hub personality.

### Outposts and crew (late, light)

Added only after the dig loop is proven fun.

- An outpost is a small **staging point** built at a discovered site: air refill, a lifting shelf, crane crew, storage.
- Outposts support deep and staged lifts and can run simple supply lines for sites the player has already cleared.
- At most three or four needs (for example: power, air, supply runs).
- Crew members have one or two traits for personality, not a needs simulation.

## Out of scope

- Combat of any kind, including reaction-based fights and FTL-style crew battles.
- A full colony simulation in the style of Oxygen Not Included.
- Crews or drones that explore undiscovered areas for the player.
- Walking around the island.

## Milestones

**M1: Lift prototype (do this first).** One room, one relic, one lift. If this is fun for ten minutes, the game works.

- One room about 60 m deep with an overhang between the relic and the surface.
- Sub moves with momentum and drag.
- One rigid-body relic with two attach points and a fixed wet weight.
- Player can attach a lift bag, add air and vent air.
- Bag volume follows the pressure model above.
- HUD shows depth, lift versus weight, and ascent rate.
- Hard impacts reduce the relic's condition.
- Success state: relic reaches the surface zone; show its condition as a percentage.
- Checks: an unvented lift from the bottom runs away and damages the relic; a careful lift succeeds in about two minutes; no failure is caused by a physics glitch.

**M2: Dive loop.** Air/power, hull rating, cargo, small salvage, surfacing, payoff screen.

**M3: Excavation and rigging depth.** Airlift sediment clearing, multiple bags, awkward relic shapes, staged lifts with the crane.

**M3b: The diver.** After a person has played M3. The lockout, the diver's swimming, its tank and the refill from the sub's, its depth limit, hand-fanning silt, a carried bag, hooking the crane by hand, and salvage in a gap the sub cannot reach.

- Checks: a dive that uses the diver for part of a dig ends with the relic aboard; the diver's air runs out sooner the deeper it is; a lockout deep costs the sub more air than one shallow; fanning next to a fragile relic never scours it; the gap's salvage cannot be reached by the sub.

**M4: World generation.** Sections, depth bands, budgeted placement, landmarks, sonar and darkness.

**M5: Hub and progression.** Shipyard, market, museum, bounties, modular hull.

**M6: Outposts and crew.**

## Tuning variables

Keep these in data files, not code, so difficulty can be adjusted without rebuilding.

- Air and power drain rates
- Hull depth rating per tier
- Cargo slots
- Air tank capacity and compressor rate
- The diver's tank, breath rate, depth limit, swim speed, fanning rate and the lockout chamber's volume
- Bag sizes and vent rate
- Relic wet weight, fragility threshold, value
- Per-band content budget
- Hazard frequency and creature territory size
- Upgrade costs

## Open questions

- **Engine and platform:** Clanker Engine, chosen 2026-11-29. Its `physics` crate (rapier, behind the engine's own types) gives the rigid bodies and their collisions; `cargo ship` gives desktop and browser builds. It has no forces, torques or joints, and sets only velocities (found 2026-11-30): the game adds its forces to velocities and keeps its own ropes. For M3's uneven rigging the ropes work out the relic's spin too, and the game takes the relic's body out and puts it back with it, since the physics cannot set a spin; a `set_spin` in the engine would end that.
- **Staged lifts (M3, 2026-11-30):** the crane's hook hangs on a cable only so deep, the bags bring the relic up to it, and hooked, the crane winches it aboard while the bags come back to the sub. A bag that breaks the surface tips and loses its air, so bags cannot finish a lift alone. A raise to a shelf and a re-rig, the design's other stage, waits for a world deep enough to need it (M4).
- **Failure penalty:** proposed default is lose the dive's cargo, keep the sub and upgrades. Harsher options change the tone from cozy to tense. M2 builds the default (2026-11-30): out of air or with the hull gone, the sub is hauled up and its hold is lost; a relic already on the crane's barge is kept.
- **Outposts:** safe once built, or can they come under threat while the player is deep?
- **Relics:** money, story, or both? Proposed: both, with major relics carrying the story.
- **The mystery:** what is at the bottom, and what do the relics add up to?
- **Crew:** named characters or anonymous hires?
- **Art direction:** flat-fill pixel art on the 320×180 canvas, chosen 2026-11-30: cool water whose color is the depth, warm sub, relics and lift bags, darkness from the engine's lights. The palette is `assets/palette.txt`.
- **Audio direction:** not discussed yet.
- **The diver (2026-12-01):** chosen in outline, with pillar 2 amended to allow it. Open: how deep its limit is against the sub's rating; whether a tether (range on a line instead of air alone) is the default or an upgrade; whether the bends belong in the game at all; and whether the sub should drift while parked before currents exist.

All numbers in this document are placeholders to be tuned in playtesting.
