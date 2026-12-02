# Submarine Salvage Game: Design Direction

Working title: Reclaimer · Status: pre-prototype · Last updated: 2026-12-01

## Pitch

A 2D side-view, non-combat underwater archaeology game. You start with a boat and a diver's kit, working shallow sites by hand, and earn your way to a small submarine that takes you deeper. Between dives the boat sails a chart of the ocean from an island hub. At each site you find relics on the seabed and get them out of the water using air: clearing sediment, rigging lift bags, and controlling the ascent to the boat's crane. Recovered relics pay for better salvage gear, fill a museum, and reveal what happened down there.

Inspirations:

- **Subnautica:** the dread of being far from safety, depth as progression.
- **Dave the Diver:** each dive is a short run with a payoff screen (ocean side only).
- **Spelunky / Dead Cells:** handcrafted chunks, shuffled within rules.
- **FTL:** a vessel made of rooms and modules, and a map of places to pick between.

## Pillars

1. **Salvage is the skill.** The dig (excavate, rig, lift) is the test of player skill. It takes the place combat would have.
2. **The player is always hands-on.** Under water the player is the diver or the sub's pilot, and nothing explores on the player's behalf. The boat and its chart are where the player chooses; the dives are where the player plays. Discovery and danger are hands-on. (Amended 2026-12-01; it was "the player is always in the sub".)
3. **Deeper is the progression.** Depth means harder, darker and more valuable. Gear unlocks depth bands, the sub first of all, and the boat's range unlocks distance; there are no explicit locks.
4. **The environment is the danger.** Pressure, darkness, currents, collapses and running out of air. Creatures are hazards to avoid, never enemies to fight.
5. **Small scope, layered.** Each system has to be fun by itself before the next one is added.

## The arc of a game

1. **The diver's act.** A new game starts with a boat, a diver's kit and a few shallow sites near the island, all in the sunlit band. The diver works them by hand: small relics, small bags, lifts to the boat's crane. Pressure is felt first in the diver's own air, which goes faster the deeper the diver is, before it is seen in a bag.
2. **The sub.** The first big purchase, at the shipyard. It opens the twilight band and the sites farther out, and brings the airlift and the sub's big tank. The diver goes on as the sub's diver, through its lockout.
3. **The deep.** Better hulls, modules and the boat's range take the player to the midnight band and the trench, where the largest relics and the story are.

The diver's act should be long enough to be a game of its own, not a tutorial, and short enough that the sub is a goal in sight. The target is to be found in play.

## Core loops

**Trip loop** (between dives)

1. At the island: sell, buy, upgrade, pick up bounties, refuel.
2. Pick a site on the chart and sail to it. Sailing costs fuel by distance.
3. Dive the site, once or more.
4. Sail on, or home.

**Dive loop** (target 3 to 8 minutes per dive)

1. Go in from the boat, as the diver or in the sub.
2. Explore the site.
3. Gather small salvage and resources; attempt a dig if one is found.
4. Decide when to turn back (air, hull, cargo).
5. Come up to the boat and a payoff screen: what was recovered, what it earned, what is now affordable.

**Dig loop** (the big moments)

1. **Find:** sonar anomaly, or a clue from a previous relic.
2. **Excavate:** clear sediment, by hand or with the airlift. Rushing damages fragile relics.
3. **Rig:** attach lift bags (and later cradles or chains) to attach points on the object.
4. **Lift:** add air, then vent on the way up to control the ascent past overhangs and currents. Shallow lifts are the twitchiest: from 10 m to the surface a bag's air doubles, from 60 m to 50 m it grows by a sixth.
5. **Recover:** hand off to the boat's crane. The crane has limited reach, so deep finds need staged lifts: raise to a shelf, re-rig, lift again.

Small salvage should be quick. Elaborate lifts are reserved for a few major relics per depth band.

## Systems

### Diver

The player's first way under water, and later the sub's hands. The diver has no hull, little air and a shallow limit, and does fine work by hand.

- **Air:** the diver has its own tank, in surface litres like the rest. Breathing costs `breath × P(depth)`, so a tank lasts half as long at 10 m as at the surface. Every number is air, not oxygen: the diver breathes air.
- **Depth:** below `diver.limit`, inside the sunlit band, the diver strains as the hull does past its rating.
- **Feel:** a small circle body, quicker to start and stop than the sub and slower at top speed, kicking its fins and trailing bubbles from its regulator. Fish dart from the diver as they do from the sub, and it can hide in the kelp.
- **Work:** the arrows swim, and `a` and `b` work what is nearest the diver: `a` fans silt by hand, rigs a carried bag, adds air at the hose or hooks the crane; `b` vents a bag. Fanning is slow and costs the diver's air, but never scours the relic.
- **Failure:** as the sub's. The diver's air or the diver's strain running out ends the dive and loses the hold.

**From the boat** (the diver's act)

- The diver goes in at the boat's ladder and comes back to it to refill the tank or end the dive.
- **The hose:** the boat's compressor sends air down a hose of fixed length. The diver fills a bag only at the hose's end, so the hose sets how deep and how far from the boat a lift can start. A better compressor and a longer hose are the boat's first upgrades.
- The diver carries a few small bags, and the boat's crane takes the relic from them, as the barge's does today.

**From the sub** (after the sub is bought)

The sub has a lockout chamber, and its pilot leaves it as a diver. The sub is then the base, the heavy tool and the way home. If the diver could do everything the sub does, the sub would only be a taxi, so the two split the work:

| The diver can | The diver cannot |
|---|---|
| Fit into crevices and caves too narrow for the sub: salvage in gaps, a relic in a cave | Run the airlift; that is the sub's heavy tool |
| Fan silt by hand without scouring the relic | Carry more than one bag, or put much air in one |
| Rig an attach point and hook the crane by hand | Go deeper than its own limit, well short of the sub's hull rating |

- **The lockout:** flooding the chamber at depth to let the diver out costs the sub `chamber × P(depth)` litres, so leaving the sub deep is dear and where to park it is a choice.
- **Refill:** the diver's tank is filled from the sub's when it locks back in. Every breath the diver takes is air not put in a bag: the "one more or head back" decision with a second dial.
- **The parked sub** holds station and drifts slowly; currents make leaving it a risk.
- **Controls:** `start` with the sub slow and away from the boat locks the diver out; `start` with the diver at the sub's hatch locks it back in. The camera follows the diver, with an arrow to the sub while the sub is off the screen.
- **Later:** decompression stops, a tether that reels the diver home, and the lockout as a module of the modular hull are out of the first pass.

### Submarine

The first big purchase.

- **Movement:** momentum and drift, not instant stops. It should feel physical.
- **Light:** headlights light a cone; the rest is dark below the sunlit band. Sonar pings briefly reveal terrain.
- **Constraints:** air, hull depth rating, cargo space. These three dials create the "one more or head back" decision.
- **Modular hull:** the sub has module slots. Larger hull classes have more slots. Upgrading, customizing and (later) crewing the sub are one system.
- **Upgrades change what you can do,** not only stats. Examples: bigger air tanks, compressor, extra manipulator arm, stronger cable, sturdier airlift, lockout chamber, drone for tight caves, decoy flare for territorial creatures.

### The boat

The player's base on the surface: where every dive starts and ends, the crane that takes a relic aboard, and the way between sites. It is never steered; it sails the chart.

- **Upgrades:** fuel tank (range), compressor and hose (the diver's lifts), crane cable (reach), and a cradle to carry the sub.
- **The crane** is today's barge crane: a hook on a cable only so deep, a winch, and the relic swung aboard.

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

### The chart and its sites

The ocean is a top-down chart: a map the player picks from, not one the player steers on. The island is one pin on it; each other pin is a site, and a site is one dive's world, side-view, in one depth band.

- **Distance is depth.** The farther a site is from the island, the deeper its water. The boat's fuel decides which sites can be reached; the player's gear decides which can be worked.

| Band | Character | Introduces | Worked by |
|---|---|---|---|
| Sunlit reef | Bright, safe, the diver's act | Basic salvage, small lifts, the hose | The diver from the boat |
| Twilight | Dim, first real darkness | The sub, sonar reliance, currents | The sub |
| Midnight | Dark, high pressure | Staged lifts, vents | A better hull |
| Trench | Hostile, narrow | Collapses, the largest relics | The best hull |

- **What the chart shows:** a site's band, its distance in fuel, and what is known of it: a rumor, a bounty that points at it, a sonar sweep from the boat. Sites are found as the game goes on, by sailing near them, by bounties and by clues from relics.
- **Keep it thin.** Its decisions are where to go, with what, and on what is known. Weather and time of day are for later, if ever. If it grows systems of its own it is a second game.
- Each site is built from **handcrafted sections** laid out semi-randomly.
- The generator works to a **budget per band**, not pure chance. Each band is guaranteed a fixed set of sites and contents (for example: N resource deposits, one wreck, one major relic site, one outpost site, one hazard room). Randomness decides which sites hold them, which sections make each site, and where the sites lie. No seed should be notably good or bad.
- **Landmarks** (a giant skeleton, a sunken lighthouse) are guaranteed, on the chart and in their sites, to help orientation.
- Assumption: the chart is generated once per save file and persists, so outposts and discovered sites stay put. Small resources may respawn.
- Every band must introduce something new: a creature, a resource, a hazard. This guards against a mid-game grind.

### Hazards (no combat)

Pressure beyond the hull's rating or the diver's limit, darkness, currents, thermal vents, collapsing structures, entanglement, low air. Territorial creatures guard some sites and are handled by avoidance, timing, light, noise or tools such as a decoy flare.

### Island hub

A pin on the chart. Menus only; no walking around. Click a building to open it.

- **Shipyard:** the sub, then hull classes, modules and gear; the boat's upgrades.
- **Market / collector:** sell salvage and resources; buy fuel.
- **Museum:** restored relics go on display. This is the long-term progress record and the main way the story is told.
- **Bounty board:** character requests ("bring me three glowing urchins") that point the player at new sites.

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
- Steering the boat: the chart is a map to pick from.

## Milestones

M1 to M3 were built with the sub before the arc above was chosen (2026-12-01). They stand as the sub's half of the game; M4 onward builds toward the arc.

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

**M4: The diver.** After a person has played M3. The diver from the boat in a shallow site of its own: swimming, its tank and the refill at the ladder, its depth limit, hand-fanning silt, small bags filled at the hose, hooking the crane by hand. Then the diver from the sub in today's room: the lockout, the refill from the sub's tank, and salvage in a gap the sub cannot reach.

- Checks: a diver alone digs out, lifts and recovers a small relic from the shallow site; the diver's air runs out sooner the deeper it is; a bag cannot be filled away from the hose; a lockout deep costs the sub more air than one shallow; fanning next to a fragile relic never scours it; the gap's salvage cannot be reached by the sub.

**M5: The chart.** The boat, the chart screen, the island as a pin, three or four handcrafted sites in the sunlit and twilight bands, fuel and range, and a trip from the island to a site and back.

- Checks: a site beyond the boat's fuel cannot be sailed to; a trip out and home spends the fuel its distance says; a dive at each site starts and ends at the boat.

**M6: Hub and the first act.** Shipyard (the sub as the first big purchase, then modules and the boat's upgrades), market, museum, bounties, and a save. A new game starts with a boat and a diver and no sub.

- Checks: a new game has no sub; a pilot can earn the sub in the diver's act within its target length; a twilight site cannot be worked before the sub; a save restores the chart, the bank and the gear.

**M7: World generation.** Sites built from sections to a budget per band, the chart laid out from the seed, landmarks, the midnight and trench bands, sonar and darkness.

**M8: Outposts and crew.**

## Tuning variables

Keep these in data files, not code, so difficulty can be adjusted without rebuilding.

- Air and power drain rates
- Hull depth rating per tier
- Cargo slots
- Air tank capacity and compressor rate
- The diver's tank, breath rate, depth limit, swim speed, fanning rate and the lockout chamber's volume
- The boat's fuel, fuel per unit of distance, hose length and compressor rate
- Bag sizes and vent rate
- Relic wet weight, fragility threshold, value
- Per-band content budget
- Hazard frequency and creature territory size
- Upgrade costs, and the sub's price

## Open questions

- **Engine and platform:** Clanker Engine, chosen 2026-11-29. Its `physics` crate (rapier, behind the engine's own types) gives the rigid bodies and their collisions; `cargo ship` gives desktop and browser builds. It has no forces, torques or joints, and sets only velocities (found 2026-11-30): the game adds its forces to velocities and keeps its own ropes. For M3's uneven rigging the ropes work out the relic's spin too, and the game takes the relic's body out and puts it back with it, since the physics cannot set a spin; a `set_spin` in the engine would end that.
- **Staged lifts (M3, 2026-11-30):** the crane's hook hangs on a cable only so deep, the bags bring the relic up to it, and hooked, the crane winches it aboard while the bags come back to the sub. A bag that breaks the surface tips and loses its air, so bags cannot finish a lift alone. A raise to a shelf and a re-rig, the design's other stage, waits for a site deep enough to need it (M7).
- **Failure penalty:** proposed default is lose the dive's cargo, keep the sub and upgrades. Harsher options change the tone from cozy to tense. M2 builds the default (2026-11-30): out of air or with the hull gone, the sub is hauled up and its hold is lost; a relic already on the crane's barge is kept. The diver's failure is the same: hauled up, the hold lost, the gear kept.
- **Outposts:** safe once built, or can they come under threat while the player is deep?
- **Relics:** money, story, or both? Proposed: both, with major relics carrying the story.
- **The mystery:** what is at the bottom, and what do the relics add up to?
- **Crew:** named characters or anonymous hires?
- **Art direction:** flat-fill pixel art on the 320×180 canvas, chosen 2026-11-30: cool water whose color is the depth, warm sub, relics and lift bags, darkness from the engine's lights. The palette is `assets/palette.txt`. The chart's look is not chosen yet.
- **Audio direction:** not discussed yet.
- **The diver (2026-12-01):** chosen in outline, with pillar 2 amended to allow it. Open: how deep its limit is against the sub's rating; whether a tether (range on a line instead of air alone) is the default or an upgrade; whether the bends belong in the game at all; and whether the sub should drift while parked before currents exist.
- **The arc (2026-12-01):** the diver first, the sub bought, the boat sailing a chart. Open: how long the diver's act is (target: long enough to be a game, short enough that the sub is in sight); whether a dive's payoff is banked at once, as today, or only when the boat is home; whether the boat can be lost or stranded with no fuel; and whether a trip is one dive or many.

All numbers in this document are placeholders to be tuned in playtesting.
