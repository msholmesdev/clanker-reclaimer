# Reclaimer

A side-view, non-combat submarine salvage game on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. `docs/design.md` is the design and its milestones, M1 to M8: build them in order. `docs/plan.md` is the status, what is built, what is next and what is known to be wrong: read it before any code, and bring it up to date before a session ends.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine`, `serde` and `physics`, the engine's rigid bodies. `../clanker-engine/docs/physics.md` is its API: it has no forces, torques or joints, only `set_velocity`.

## The project

- The canvas is 320×180. The window scales it ×4, and screenshots ×2 unless `--scale` says otherwise.
- The origin is top-left, +x is right, +y is down. Units are pixels and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- The game is M4, the diver, built on M3: one room, one relic of three kinds buried in silt, an airlift to dig it out, a bag at each of its attach points, the crane's hook to bring it to, small salvage, and a dive that ends at the barge with a payoff. The sub's pilot locks out as a diver, and a shallow reef (`start = "reef"`) is worked by the diver alone from the barge, with no sub. A pixel is a sixth of a meter (`PX_PER_M`), and the surface is at y 32 (`SURFACE_Y`).
- `src/lib.rs` is `World`, `Event` and the `impl Game`, whose `NAME` is `reclaimer` and `TITLE` `Reclaimer`. Its `step` calls each system in order, and its modules are one a system:
  - `src/lift.rs`: the pressure model of the design, plain functions.
  - `src/sub.rs`: the sub, a circle body, and how input drives it.
  - `src/relic.rs`: the relic's kinds and their forms (`FORMS`: box, attach points, sprite), knocks, the strain of a tilt, and its fate.
  - `src/load.rs`: the bags, the ropes and the crane's cable, and `work`, what the buttons work on now, for the diver while it is out, else the sub.
  - `src/crane.rs`: the hook, the winch, and the relic swung aboard.
  - `src/airlift.rs`: the silt and the airlift that clears it: the pull on every cell within `airlift.bite` of the nozzle (`World::pulls`), shared by the diver's fanning, the silt drawn as a mound that sinks as it is drawn off, and the airlift's hose, nozzle, grains and work light.
  - `src/salvage.rs`: the small salvage, where it lies, what it is worth, and the hold.
  - `src/dive.rs`: air, the hull's rating, docking at the barge, how a dive ends, its payoff, and the bank that outlives it.
  - `src/diver.rs`: the diver, a circle body of radius 3 out of a vessel: its own tank, breathed at `diver.breathe` times the pressure, its strain past `diver.limit`, the boat's ladder at its bow (`LADDER`) that fills its tank, the hose from the barge's reel (`REEL`) within whose `diver.hose` it fills a bag, fanning silt by hand, and the sub's lockout. `World::player` is the diver while it is out, else the sub.
  - `src/life.rs`: the sea's life, for show, touching no body and changing nothing of the game: schools of fish (state) that loop round their homes, dart from the sub within `life.wary` and keep out of rock; kelp on the tops of rock, away from the relic and the silt, that sways and leans from the sub; and jellyfish that drift and glow in the deep. Where each is comes from the map and the seed, not the world's `rng`.
  - `src/view.rs`: the frame: the room, the sub with its propeller, wake, beam, lens and beacon, and the lights.
  - `src/sea.rs`: the sea behind the room, none of it state: the sky, the water whose color is its depth, the canyon's far walls (a `Darker` silhouette behind `parallax`), the sun's rays, drifting snow, the surface's swell, and the sun, one light high over the surface that brings the deep ambient up to white there, so the light falls off down the screen. The lamp is dimmed where the sun is strong (`view::lamp_strength`).
  - `src/hud.rs`: the HUD, drawn after the lights, gauges and not lines of text: the dials at the top right (a bar of the sub's air and of its hull, a bar of the diver's air and of what it can bear while it is out, the depth, a pip a slot of the hold), a bar of suction over the sub while the airlift sucks, the load's gauges beside the relic (the bags' lift up to a mark at its weight, a needle for how fast it rises or sinks, its condition under them, and a spirit level for a kind that must be kept level), an arrow with its depth while it is off the screen, the hint and the payoff screen. Each gauge's fill is tagged `dial` with an id of `hud`, which the tests read.
  - `src/scenarios.rs`: the starts, `dive`, `shaft`, `drop` and `reef`, named by the tuning's `start`. A map's `hook` spawn sets how deep the crane's hook hangs there (`World::hook_depth`), and each `crevice` spawn always holds the salvage kind worth most.
  - `src/colors.rs`: the palette's colors the code draws with.
  - `src/tuning.rs`: `Tuning`, a struct a table.
- The sub's air is surface litres in its tank: breath, thrust, the airlift, the lockout's flooding and every litre the sub puts in a bag come out of it. Deeper than `dive.rating` the hull strains. The diver's own tank is filled at the ladder or, locking back in, from the sub's; deeper than `diver.limit` it strains. Empty air, the hull gone or the diver strained out (`Blackout`) ends the dive with the hold lost; `start` under the barge, the sub's pilot aboard or with no sub the diver at the ladder, ends it and sells the hold. The relic is paid for once the crane has it aboard.
- A lift is two stages: the bags bring the relic up to the crane's hook, which hangs only `crane.cable` deep; hooked, the bags come back aboard and the winch takes it up. A bag that breaks the surface tips and loses its air, so a runaway lift falls back.
- `a` works on whatever is nearest the diver while it is out, else the sub: silt it all but touches first, then a bag, a bare attach point, the hook, or silt within reach. The hook ranks behind anything else in reach until the relic is near enough it to hook. The sub airlifts silt, drawing off the cells round its nozzle too, less farther out; silt touching the relic scours it while the pull it feels is above `airlift.gentle`. The diver fans silt by hand, slowly, stirring the cells round it, and never scours it.
- The sub, the relic and the bags are bodies in `physics` with no gravity: every force is the game's, added to a body's velocity before each physics step. The ropes are the game's too, and pull on the attach points, so an uneven pull turns the relic. The physics sets no spin, so `World::move_relic` takes the relic's body out and puts it back to give it a new one. Silt is fixed bodies, one a cell, taken out as it is cleared.
- `tuning.toml` holds the tuning, a table a system: `[water]`, `[sub]`, `[relic]` (with its `kinds`, and `kind`, a name or `seed`), `[bag]`, `[crane]`, `[airlift]`, `[dive]`, `[diver]`, `[salvage]` and `[life]`, in meters, kilograms, litres and seconds. A relic kind must have a `relic::FORMS` entry and a sprite of its name.
- `assets/room.map` is the room, 40 by 52 cells of 8, its `o` cells the places salvage may lie, its `s` cells the silt over the relic and its `c` the end of a crevice into the overhang too narrow for the sub; it defines the kinds, tiles and scatter every map uses. `assets/reef.map` is the reef, 40 by 30, the diver's site from the barge, its relic on a flat at 21 m near under the hook (`H`, at 9 m), a plateau out of the hose's reach with a crevice, and the diver's start at the ladder (`D`). `assets/art.sprites` is the rock, the sub (a work submersible of 22 by 13, its propeller in two frames, broadside and edge on, from parts and poses), the diver (`diver`, two kicks and upright), the `boat` at the surface whose ladder and hose reel `diver::LADDER` and `REEL` sit on and whose jib ends at the crane's `PULLEY`, the relics (`tablet`, `column`, `vase`), `silt`, the salvage (`coins`, `amphora`, `idol`; a kind of `[salvage]` must be one of `salvage::SPRITES`), the sea's life (`minnow`, `striper`, `lantern`, `jelly`, `frond`, and `weed`, small plants the map scatters on the tops of rock), `bag`, a lift bag in eight frames from an empty sleeve to full, which `view::bag_frame` picks by the litres it holds now, so it swells as it rises, and the HUD's `dials` and `pointer`. Asset files go in `assets/`, each listed in `Game::ASSETS`.
- `assets/palette.txt` is the game's colors, 31 of the engine's 32, each material a ramp from dark to light: `water` (keys `1` to `7`, trench to surface), `rock`, `silt`, `hull`, `stone`, `rust`, `bag` and `kelp`, with `k` ink, `w` foam and `c` glow in no ramp. One slot is spare.
- The art is flat-fill pixel art: fill a sprite in its ramps' middle keys with `shade topleft` and `outline ramp k`. Water is cool and its color is the depth; the sub (`hull`), relics (`stone`) and lift bags (`bag`) are the warm things. Darkness is the engine's lights layer, not paint, and the HUD is drawn after it: `w` for a readout, `Y` for caution, `b` for danger.
- The game's controls: the arrows fly the sub, or swim the diver while it is out; `a` works what is nearest: held on silt the sub airlifts and the diver fans, pressed at a bare attach point it rigs a bag, held at a bag it adds air (the diver's only within the hose's reach), pressed at the hook with the relic near it hooks the crane; `b` held at a bag vents it; salvage is taken by touch; `start` with the sub still and away from the barge locks the diver out, and at the sub's hatch locks it back in; `start` under the barge at the surface ends the dive, and `start` on the payoff dives again.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. The guide has the rest.
- The tests, a file a system: `tests/lift.rs`, `tests/sub.rs`, `tests/relic.rs`, `tests/load.rs`, `tests/crane.rs`, `tests/airlift.rs` for the silt, the pull and how they are drawn, `tests/salvage.rs`, `tests/dive.rs`, `tests/world.rs` for the game as a whole, `tests/sea.rs` for the water, the light and the sub as drawn, `tests/life.rs` for the fish, kelp and jellyfish, `tests/palette.rs`, `tests/dependencies.rs`, `tests/diver.rs` for the diver, its tank, the ladder, the hose, fanning, the lockout and the crevice, `tests/careful_lift.rs`, where a pilot flies a whole dive for each kind of relic from the state, digs, rigs, lifts to the hook and docks, and writes its input to `out/test/careful_KIND.json` for `cargo sim run --set relic.kind=KIND --script`, and `tests/careful_diver.rs`, the same for a diver alone on the reef, which fans the silt, fills the bags down the hose, refills at the ladder when low, hooks and climbs aboard, written to `out/test/careful_diver_KIND.json` for `cargo sim run --set start=reef --set relic.kind=KIND --script`. `tests/common/mod.rs` is what they share, with helpers that put the sub, the diver or the relic somewhere, clear the silt, rig every point, and read a gauge of the HUD (`dial`).
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for every system from it.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --set start=shaft --set relic.kind=vase --input "a wait:5 a:600 wait:3000"`: a scenario start and a kind of relic with a script, here an unvented lift that broaches.
- `cargo sim run --input "right:40 right+a:20"`: run a script headless. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
