//! The HUD, drawn after the lights so it never dims: the sub's dials, the load's
//! gauges beside the relic, a hint of what the buttons do now, the controls'
//! panel while it is up, and the payoff once the dive has ended. It is gauges, not lines of text, so the water stays
//! in view: `w` is a reading, `Y` caution and `b` danger.

use engine::prelude::*;

use crate::colors::*;
use crate::dive::{Ending, Payoff};
use crate::load::Work;
use crate::relic::lean;
use crate::sub::SUB_RADIUS;
use crate::{Fate, World};

/// The dials, a panel at the top right: a bar of the sub's air and of its hull,
/// a bar of the diver's air and of what it can bear while it is out, the depth
/// and a pip a slot of the hold. This is its size with two bars.
const DIALS: Rect = Rect::new(250.0, 2.0, 68.0, 31.0);
/// The height of a row of the dials.
const ROW: f32 = 8.0;
/// The length of the air's bar and the hull's, in pixels.
pub const BAR: f32 = 52.0;
/// The length of the airlift's bar, over the sub while it sucks.
pub const SUCTION_BAR: f32 = 16.0;
/// The height of the load's two gauges, the lift and the rate.
pub const GAUGE: f32 = 23.0;
/// The lift gauge is full at this many times the relic's weight, and the rate
/// gauge at this many times the safe rate, either way.
pub const OVER: f32 = 1.5;
/// The width of the load's condition bar and its level.
pub const STRIP: f32 = 13.0;

const LINE: f32 = 10.0;
const HINT_Y: f32 = 168.0;

/// Under this share of the hull it reads as danger.
const HULL_DANGER: f32 = 0.3;

/// Steps a blink is on, and off.
const BLINK: u32 = 20;

/// The fill of each gauge is tagged `dial` with one of these, so a test, or
/// `--pick`, reads the gauge and not its pixels.
pub const AIR: u32 = 0;
pub const HULL_LEFT: u32 = 1;
pub const SUCTION: u32 = 2;
pub const LIFT: u32 = 3;
pub const RATE: u32 = 4;
pub const LEVEL: u32 = 5;
pub const CONDITION: u32 = 6;
pub const DIVER_AIR: u32 = 7;
pub const DIVER_HEALTH: u32 = 8;

/// The frames of the `dials` sprite: the sub's air, its hull, the diver's tank
/// and the diver.
const ICON_AIR: u32 = 0;
const ICON_HULL: u32 = 1;
const ICON_DIVER_AIR: u32 = 2;
const ICON_DIVER: u32 = 3;

/// The dials' panel, its height by its bars.
fn panel(world: &World) -> Rect {
    let rows = bars(world).len() as f32;
    Rect::new(DIALS.x, DIALS.y, DIALS.w, DIALS.h + (rows - 2.0) * ROW)
}

/// The dials' bars: each its share, its color, its id and its icon.
fn bars(world: &World) -> Vec<(f32, Color, u32, u32)> {
    let readout = world.readout();
    let low = world.tuning.dive.low_air;
    let air_color = |share: f32| {
        if share < low / 2.0 {
            BAG
        } else if share < low {
            HULL_LIGHT
        } else {
            FOAM
        }
    };
    let worn = |share: f32, straining: bool| {
        if share < HULL_DANGER {
            BAG
        } else if straining || share < 1.0 {
            HULL_LIGHT
        } else {
            FOAM
        }
    };
    let mut bars = Vec::new();
    if world.has_sub() {
        bars.push((readout.air, air_color(readout.air), AIR, ICON_AIR));
        bars.push((
            readout.hull,
            worn(readout.hull, world.straining()),
            HULL_LEFT,
            ICON_HULL,
        ));
    }
    if let (Some(air), Some(health)) = (readout.diver_air, readout.diver_health) {
        bars.push((air, air_color(air), DIVER_AIR, ICON_DIVER_AIR));
        bars.push((
            health,
            worn(health, world.diver_straining()),
            DIVER_HEALTH,
            ICON_DIVER,
        ));
    }
    bars
}
/// The controls' panel, under the dials: its left, top and width; its height is by its rows.
const HELP: Rect = Rect::new(36.0, 44.0, 248.0, 0.0);
/// The height of a row of the controls' panel.
const HELP_LINE: f32 = 9.0;

/// The payoff screen.
const PAYOFF: Rect = Rect::new(28.0, 20.0, 264.0, 138.0);

/// What is behind a group of gauges, so they read over rock or water.
fn shade() -> Color {
    INK.with_alpha(190)
}

/// The pixels of a bar `length` long that a share from 0 to 1 fills.
pub fn bar(share: f32, length: f32) -> f32 {
    (share.clamp(0.0, 1.0) * length).round()
}

/// `camera` is the world's, for the gauges that go with the sub and the relic;
/// the frame's own is the canvas's by now.
pub fn draw(world: &World, d: &mut DrawList, camera: Vec2) {
    match &world.payoff {
        Some(payoff) => payoff_screen(payoff, world.career.dives, d),
        None => {
            load(world, d, camera);
            suction(world, d, camera);
            dials(world, d);
            fate(world, d);
            if world.help {
                help(world, d);
            }
            if let Some(hint) = hint(world) {
                let w = hint.len() as f32 * 8.0;
                let pos = vec2(((CANVAS_W as f32 - w) / 2.0).floor(), HINT_Y);
                d.rect(Rect::new(pos.x - 3.0, pos.y - 2.0, w + 5.0, 12.0), shade())
                    .tag("hud", 6);
                d.text(pos, hint, FOAM).tag("hud", 7);
            }
        }
    }
}

/// The dials: the air and the hull as bars, and the diver's while it is out,
/// the depth, and the hold as pips.
fn dials(world: &World, d: &mut DrawList) {
    let readout = world.readout();
    let low = world.tuning.dive.low_air;
    let blink = (world.tick / BLINK).is_multiple_of(2);
    let straining = world.straining() || world.diver_straining();
    let depth_color = if straining { HULL_LIGHT } else { FOAM };
    let dials = panel(world);
    d.rect(dials, shade()).tag("hud", 20);

    let x = dials.x + 3.0;
    let bars = bars(world);
    let rows = bars.len() as f32;
    for (row, (share, color, id, icon)) in bars.into_iter().enumerate() {
        let y = dials.y + 3.0 + row as f32 * ROW;
        d.sprite("dials", vec2(x, y))
            .frame(icon)
            .tag("hud", 21 + row as u32);
        let trough = Rect::new(x + 10.0, y + 1.0, BAR, 5.0);
        d.rect(trough, WATER_2);
        d.rect(Rect::new(trough.x, trough.y, bar(share, BAR), 5.0), color)
            .tag("dial", id);
        if id == AIR || id == DIVER_AIR {
            // A notch where the air reads low.
            d.rect(Rect::new(trough.x + bar(low, BAR), trough.y, 1.0, 2.0), INK);
        }
        if color == BAG && blink {
            d.rect_outline(
                Rect::new(trough.x - 1.0, trough.y - 1.0, BAR + 2.0, 7.0),
                BAG,
            );
        }
    }

    let below = dials.y + 4.0 + rows * ROW;
    let depth = format!("{:.1}m", readout.depth.max(0.0));
    d.text(vec2(x, below), depth, depth_color).tag("hud", 23);

    // The hold, a pip a slot from the right: full ones first.
    let (size, step) = if readout.slots <= 3 {
        (5.0, 6.0)
    } else {
        (3.0, 4.0)
    };
    let held = if readout.cargo >= readout.slots {
        HULL_LIGHT
    } else {
        HULL
    };
    let left = dials.right() - 2.0 - readout.slots as f32 * step;
    for slot in 0..readout.slots {
        let pip = Rect::new(left + slot as f32 * step, below + 2.0, size, size);
        if slot < readout.cargo {
            d.rect(pip, held).tag("held", slot);
        } else {
            d.rect_outline(pip, ROCK_LIGHT).tag("slot", slot);
        }
    }
}

/// The airlift's suction, a bar over the sub while it sucks, notched where it
/// stops being gentle.
fn suction(world: &World, d: &mut DrawList, camera: Vec2) {
    let suction = world.airlift.suction;
    let Some(sub) = world.physics.body(world.sub.id) else {
        return;
    };
    if suction <= 0.0 {
        return;
    }
    let gentle = world.tuning.airlift.gentle;
    let color = if world.airlift.scouring {
        BAG
    } else if suction > gentle {
        HULL_LIGHT
    } else {
        FOAM
    };
    let at = sub.pos - camera;
    let x = (at.x - SUCTION_BAR / 2.0).round();
    let y = (at.y - SUB_RADIUS - 9.0).round().max(2.0);
    d.rect(Rect::new(x - 1.0, y - 1.0, SUCTION_BAR + 2.0, 5.0), shade())
        .tag("hud", 24);
    d.rect(Rect::new(x, y, SUCTION_BAR, 3.0), WATER_2);
    d.rect(Rect::new(x, y, bar(suction, SUCTION_BAR), 3.0), color)
        .tag("dial", SUCTION);
    d.rect(Rect::new(x + bar(gentle, SUCTION_BAR), y, 1.0, 1.0), INK);
}

/// What became of the relic, once it is out of the water: a line under the dials.
fn fate(world: &World, d: &mut DrawList) {
    let (line, color) = match world.relic.fate {
        Some(Fate::Recovered { condition, .. }) => {
            (format!("RELIC ABOARD {condition:3.0}%"), HULL_LIGHT)
        }
        Some(Fate::Destroyed { .. }) => ("RELIC BROKEN".to_string(), BAG),
        None => return,
    };
    let w = line.len() as f32 * 8.0;
    let dials = panel(world);
    let pos = vec2(dials.right() - w - 2.0, dials.bottom() + 4.0);
    d.rect(Rect::new(pos.x - 3.0, pos.y - 2.0, w + 5.0, 12.0), shade())
        .tag("hud", 30);
    d.text(pos, line, color).tag("hud", 31);
}

/// The load's gauges, beside the relic while it is in the water, so the eye
/// stays on the lift: the bags' lift against the relic's weight, how fast it
/// rises or sinks, its condition under them, and for a kind that must be kept
/// level a spirit level over them. Off the screen, an arrow and its depth.
fn load(world: &World, d: &mut DrawList, camera: Vec2) {
    let Some(relic) = world.physics.body(world.relic.id) else {
        return;
    };
    if world.relic.fate.is_some() {
        return;
    }
    let readout = world.readout();
    let at = relic.pos - camera;
    let (canvas_w, canvas_h) = (CANVAS_W as f32, CANVAS_H as f32);

    if at.y < 0.0 || at.y > canvas_h {
        let below = at.y > canvas_h;
        let x = at.x.clamp(8.0, canvas_w - 8.0).round();
        let y = if below {
            HINT_Y - 10.0
        } else {
            panel(world).bottom() + 18.0
        };
        let depth = format!("{:.0}m", readout.load_depth.unwrap_or(0.0).max(0.0));
        let w = depth.len() as f32 * 8.0;
        let text_x = if x - 7.0 - w < 2.0 {
            x + 7.0
        } else {
            x - 7.0 - w
        };
        d.rect(Rect::new(text_x - 2.0, y - 6.0, w + 3.0, 12.0), shade())
            .tag("hud", 32);
        d.text(vec2(text_x, y - 4.0), depth, STONE_LIGHT)
            .tag("hud", 33);
        d.sprite("pointer", vec2(x, y))
            .frame(u32::from(!below))
            .tag("hud", 34);
        return;
    }

    // Hooked, the bags are aboard and the winch has it: no lift, and no level.
    let hooked = world.crane.hooked;
    let level = if hooked {
        None
    } else {
        readout.tilt.zip(world.relic_kind().max_tilt)
    };
    let w = if hooked { 10.0 } else { STRIP + 4.0 };
    let h = GAUGE + 8.0 + if level.is_some() { 5.0 } else { 0.0 };
    let form = world.relic_form();
    let half = form.w.max(form.h) / 2.0;
    let mut x = at.x + half + 6.0;
    if x + w > canvas_w - 2.0 {
        x = at.x - half - 6.0 - w;
    }
    let x = x.round();
    let y = (at.y - h / 2.0 - 4.0).clamp(2.0, HINT_Y - 4.0 - h).round();
    d.rect(Rect::new(x, y, w, h), shade()).tag("hud", 35);

    let mut top = y + 2.0;
    if let Some((tilt, most)) = level {
        // A spirit level: the bubble runs to the high end, and is over a mark
        // at the most the relic bears.
        let color = if tilt > most {
            BAG
        } else if tilt > 0.6 * most {
            HULL_LIGHT
        } else {
            FOAM
        };
        let middle = x + 2.0 + (STRIP - 1.0) / 2.0;
        let run = (-lean(relic.angle) / most * 3.0).clamp(-5.0, 5.0).round();
        d.rect(Rect::new(x + 2.0, top, STRIP, 3.0), WATER_2);
        d.rect(Rect::new(middle - 3.0, top, 1.0, 3.0), ROCK_LIGHT);
        d.rect(Rect::new(middle + 3.0, top, 1.0, 3.0), ROCK_LIGHT);
        d.rect(Rect::new(middle - 1.0 + run, top, 3.0, 3.0), color)
            .tag("dial", LEVEL);
        top += 5.0;
    }
    let bottom = top + GAUGE;

    let mut gauge_x = x + 2.0;
    if !hooked {
        // The bags' lift, in their color, up to a mark at the relic's weight.
        let weight = (GAUGE / OVER).round();
        let lift = (readout.lift / readout.weight * weight)
            .round()
            .clamp(0.0, GAUGE);
        let color = if readout.lift >= readout.weight {
            HULL_LIGHT
        } else {
            BAG
        };
        d.rect(Rect::new(gauge_x + 1.0, top, 4.0, GAUGE), WATER_2);
        d.rect(Rect::new(gauge_x + 1.0, bottom - lift, 4.0, lift), color)
            .tag("dial", LIFT);
        d.rect(Rect::new(gauge_x, bottom - weight, 6.0, 1.0), STONE_LIGHT);
        gauge_x += 7.0;
    }

    // How fast it rises, up from the middle, or sinks, down from it: the ends
    // are past the safe rate.
    let safe = world.tuning.crane.safe_rate;
    // Under a twentieth it reads as still.
    let rate = if readout.ascent_rate.abs() < 0.05 {
        0.0
    } else {
        readout.ascent_rate
    };
    let color = if rate.abs() > safe {
        BAG
    } else if rate.abs() > 0.7 * safe {
        HULL_LIGHT
    } else {
        FOAM
    };
    let half_gauge = (GAUGE - 1.0) / 2.0;
    let middle = top + half_gauge;
    let run = (rate / safe * half_gauge / OVER)
        .round()
        .clamp(-half_gauge, half_gauge);
    let danger = half_gauge - (half_gauge / OVER).round();
    d.rect(Rect::new(gauge_x + 1.0, top, 4.0, GAUGE), WATER_2);
    d.rect(Rect::new(gauge_x + 1.0, top, 4.0, danger), RUST_DARK);
    d.rect(
        Rect::new(gauge_x + 1.0, bottom - danger, 4.0, danger),
        RUST_DARK,
    );
    d.rect(Rect::new(gauge_x + 1.0, middle, 4.0, 1.0), ROCK_LIGHT);
    if run > 0.0 {
        d.rect(Rect::new(gauge_x + 1.0, middle - run, 4.0, run), color);
    } else if run < 0.0 {
        d.rect(Rect::new(gauge_x + 1.0, middle + 1.0, 4.0, -run), color);
    }
    d.rect(Rect::new(gauge_x, middle - run, 6.0, 1.0), color)
        .tag("dial", RATE);

    // Its condition, in its own color: what it has lost reads as danger.
    let strip = w - 4.0;
    let lost = ((100.0 - readout.condition) / 100.0 * strip)
        .ceil()
        .clamp(0.0, strip);
    d.rect(Rect::new(x + 2.0, bottom + 2.0, strip, 2.0), BAG);
    d.rect(
        Rect::new(x + 2.0, bottom + 2.0, strip - lost, 2.0),
        STONE_LIGHT,
    )
    .tag("dial", CONDITION);
}

/// What the player can do now, or must, as one line.
pub fn hint(world: &World) -> Option<&'static str> {
    if world.payoff.is_some() {
        return None;
    }
    match world.work() {
        Some(Work::Rig(_)) => return Some("Z: RIG A LIFT BAG"),
        Some(Work::Bag(index)) => {
            let spilling = world.bags.get(index).is_some_and(|bag| bag.spilling);
            return Some(if world.diver_out() && !world.in_hose_reach() {
                "NO HOSE HERE   X: VENT"
            } else if spilling {
                "BAG FULL   X: VENT"
            } else {
                "Z: AIR   X: VENT"
            });
        }
        Some(Work::Hook) if world.hook_in_reach() => return Some("Z: HOOK THE CRANE"),
        Some(Work::Hook) => return Some("BRING THE RELIC TO THE HOOK"),
        Some(Work::Airlift(_)) if world.airlift.scouring => {
            return Some("GENTLY: THE AIRLIFT SCOURS IT");
        }
        Some(Work::Airlift(_)) => return Some("Z: AIRLIFT THE SILT"),
        Some(Work::Fan(_)) => return Some("Z: FAN THE SILT BY HAND"),
        None => {}
    }
    if world.can_lock_in() {
        return Some("ENTER: LOCK IN");
    }
    if let Some(trouble) = world.rig_trouble() {
        return Some(trouble);
    }
    if world.docked() {
        return Some(if world.has_sub() {
            "ENTER: SURFACE AND SELL"
        } else {
            "ENTER: CLIMB ABOARD, SELL"
        });
    }
    if world.diver_straining() {
        return Some("TOO DEEP: THE DIVER STRAINS");
    }
    if world.straining() {
        return Some("TOO DEEP: THE HULL STRAINS");
    }
    if world.diver_air_low() {
        return Some(if world.has_sub() {
            "AIR LOW: BACK TO THE SUB"
        } else {
            "AIR LOW: BACK TO THE LADDER"
        });
    }
    if world.air_low() {
        return Some("AIR LOW: BACK TO THE BARGE");
    }
    if world.hold_full() && world.touching().is_some() {
        return Some("THE HOLD IS FULL");
    }
    if world.crane.hooked {
        return Some("ON THE HOOK");
    }
    if !world.bags.is_empty() {
        return Some("TOO FAR FROM THE BAGS");
    }
    if world.can_lock_out() {
        return Some("ENTER: LOCK OUT THE DIVER");
    }
    Some("ENTER: CONTROLS")
}

/// The controls' panel: each key and what it does, for the sub and its diver
/// or, with no sub, the diver alone.
pub fn controls(world: &World) -> &'static [(&'static str, &'static str)] {
    if world.has_sub() {
        &[
            ("ARROWS", "FLY THE SUB, SWIM"),
            ("Z", "DIG, RIG A BAG, AIR"),
            ("", "IT, HOOK THE CRANE"),
            ("X", "VENT A BAG"),
            ("ENTER", "SUB STOPPED:"),
            ("", " LOCK THE DIVER OUT"),
            ("", "AT THE HATCH: IN"),
            ("", "UNDER THE BARGE:"),
            ("", " SURFACE AND SELL"),
        ]
    } else {
        &[
            ("ARROWS", "SWIM THE DIVER"),
            ("Z", "FAN SILT, RIG A BAG,"),
            ("", "AIR IT, HOOK THE CRANE"),
            ("X", "VENT A BAG"),
            ("", "BAGS FILL BY THE HOSE"),
            ("ENTER", "AT THE LADDER:"),
            ("", " CLIMB ABOARD, SELL"),
            ("", "THE LADDER FILLS"),
            ("", " THE DIVER'S TANK"),
        ]
    }
}

/// The controls' panel, over the middle of the screen.
fn help(world: &World, d: &mut DrawList) {
    let rows = controls(world);
    let h = 32.0 + rows.len() as f32 * HELP_LINE;
    let panel = Rect::new(HELP.x, HELP.y, HELP.w, h);
    d.rect(panel, INK.with_alpha(225)).tag("hud", 80);
    d.rect_outline(panel, FOAM).tag("hud", 81);
    let title = "CONTROLS";
    let title_x = (panel.x + (panel.w - title.len() as f32 * 8.0) / 2.0).floor();
    d.text(vec2(title_x, panel.y + 6.0), title, HULL_LIGHT)
        .tag("hud", 82);
    let mut y = panel.y + 18.0;
    for (i, (key, what)) in rows.iter().enumerate() {
        let id = 83 + 2 * i as u32;
        d.text(vec2(panel.x + 8.0, y), *key, HULL_LIGHT).tag("hud", id);
        d.text(vec2(panel.x + 8.0 + 7.0 * 8.0, y), *what, FOAM)
            .tag("hud", id + 1);
        y += HELP_LINE;
    }
    let close = "ANY KEY: CLOSE";
    let close_x = (panel.x + (panel.w - close.len() as f32 * 8.0) / 2.0).floor();
    d.text(vec2(close_x, y + 3.0), close, WATER_7).tag("hud", 79);
}

/// The end of the dive: how it ended, each line it earned, the total and the
/// bank, and the dials as they were.
fn payoff_screen(payoff: &Payoff, dives: u32, d: &mut DrawList) {
    let center = |text: &str| ((CANVAS_W as f32 - text.len() as f32 * 8.0) / 2.0).floor();
    let (title, title_color, note) = match payoff.ending {
        Ending::Surfaced => ("SURFACED", HULL_LIGHT, "SOLD AT THE BARGE"),
        Ending::OutOfAir => ("OUT OF AIR", BAG, "HAULED UP, THE HOLD LOST"),
        Ending::HullBreached => ("HULL BREACHED", BAG, "HAULED UP, THE HOLD LOST"),
        Ending::Blackout => ("BLACKED OUT", BAG, "HAULED UP, THE HOLD LOST"),
    };
    let heading = format!("DIVE {dives}: {title}");
    let seconds = payoff.frames / HZ;
    let dials = format!(
        "TIME {}:{:02}  AIR {:.0}%  HULL {:.0}%",
        seconds / 60,
        seconds % 60,
        payoff.air * 100.0,
        payoff.hull * 100.0
    );
    let left = PAYOFF.x + 12.0;
    let detail_x = left + 9.0 * 8.0;
    let value_x = PAYOFF.right() - 12.0 - 5.0 * 8.0;

    let mut lines = Vec::new();
    for line in payoff.lines.iter().take(5) {
        let value = if line.kept {
            format!("{:>5}", line.value)
        } else if line.value > 0 {
            " LOST".to_string()
        } else {
            "    -".to_string()
        };
        let color = if line.kept { FOAM } else { ROCK_LIGHT };
        lines.push((line.name.clone(), line.detail.clone(), value, color));
    }

    d.rect(PAYOFF, INK.with_alpha(225)).tag("hud", 40);
    d.rect_outline(PAYOFF, FOAM).tag("hud", 41);
    let mut text = |pos: Vec2, line: String, color: Color, id: u32| {
        d.text(pos, line, color).tag("hud", id);
    };
    text(
        vec2(center(&heading), PAYOFF.y + 8.0),
        heading.clone(),
        title_color,
        42,
    );
    text(
        vec2(center(note), PAYOFF.y + 20.0),
        note.to_string(),
        WATER_7,
        43,
    );
    let mut y = PAYOFF.y + 36.0;
    for (i, (name, detail, value, color)) in lines.into_iter().enumerate() {
        let id = 50 + 3 * i as u32;
        text(vec2(left, y), name, color, id);
        text(vec2(detail_x, y), detail, color, id + 1);
        text(vec2(value_x, y), value, color, id + 2);
        y += LINE;
    }
    let rule_y = PAYOFF.y + 36.0 + 5.0 * LINE;
    let total = format!("{:>5}", payoff.total);
    let bank = format!("{:>5}", payoff.bank);
    text(vec2(left, rule_y + 2.0), "TOTAL".into(), HULL_LIGHT, 70);
    text(vec2(value_x, rule_y + 2.0), total, HULL_LIGHT, 71);
    text(vec2(left, rule_y + 12.0), "BANK".into(), FOAM, 72);
    text(vec2(value_x, rule_y + 12.0), bank, FOAM, 73);
    text(
        vec2(center(&dials), rule_y + 26.0),
        dials.clone(),
        WATER_7,
        74,
    );
    let again = "ENTER: DIVE AGAIN";
    text(vec2(center(again), rule_y + 40.0), again.into(), FOAM, 75);
    d.rect(Rect::new(left, rule_y - 1.0, PAYOFF.w - 24.0, 1.0), WATER_5)
        .tag("hud", 76);
}
