//! The HUD, drawn after the lights so it never dims: the sub's dials, the load's
//! gauges beside the relic, a hint of what the buttons do now, and the payoff
//! once the dive has ended. It is gauges, not lines of text, so the water stays
//! in view: `w` is a reading, `Y` caution and `b` danger.

use engine::prelude::*;

use crate::colors::*;
use crate::dive::{Ending, Payoff};
use crate::load::Work;
use crate::relic::lean;
use crate::sub::SUB_RADIUS;
use crate::{Fate, World};

/// The sub's dials, a panel at the top right: a bar of air, a bar of hull, the
/// depth and a pip a slot of the hold.
const DIALS: Rect = Rect::new(250.0, 2.0, 68.0, 31.0);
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

/// The sub's dials: air and hull as bars, the depth, and the hold as pips.
fn dials(world: &World, d: &mut DrawList) {
    let readout = world.readout();
    let low = world.tuning.dive.low_air;
    let blink = (world.tick / BLINK).is_multiple_of(2);
    let depth_color = if world.straining() { HULL_LIGHT } else { FOAM };
    let air_color = if readout.air < low / 2.0 {
        BAG
    } else if readout.air < low {
        HULL_LIGHT
    } else {
        FOAM
    };
    let hull_color = if readout.hull < HULL_DANGER {
        BAG
    } else if world.straining() || readout.hull < 1.0 {
        HULL_LIGHT
    } else {
        FOAM
    };
    d.rect(DIALS, shade()).tag("hud", 20);

    let x = DIALS.x + 3.0;
    let bars = [
        (readout.air, air_color, AIR),
        (readout.hull, hull_color, HULL_LEFT),
    ];
    for (row, (share, color, id)) in bars.into_iter().enumerate() {
        let y = DIALS.y + 3.0 + row as f32 * 8.0;
        d.sprite("dials", vec2(x, y))
            .frame(row as u32)
            .tag("hud", 21 + row as u32);
        let trough = Rect::new(x + 10.0, y + 1.0, BAR, 5.0);
        d.rect(trough, WATER_2);
        d.rect(Rect::new(trough.x, trough.y, bar(share, BAR), 5.0), color)
            .tag("dial", id);
        if id == AIR {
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

    let depth = format!("{:.1}m", readout.sub_depth.max(0.0));
    d.text(vec2(x, DIALS.y + 20.0), depth, depth_color)
        .tag("hud", 23);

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
    let left = DIALS.right() - 2.0 - readout.slots as f32 * step;
    for slot in 0..readout.slots {
        let pip = Rect::new(left + slot as f32 * step, DIALS.y + 22.0, size, size);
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
    let pos = vec2(DIALS.right() - w - 2.0, DIALS.bottom() + 4.0);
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
            DIALS.bottom() + 18.0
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
            return Some(if spilling {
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
        None => {}
    }
    if let Some(trouble) = world.rig_trouble() {
        return Some(trouble);
    }
    if world.docked() {
        return Some("ENTER: SURFACE AND SELL");
    }
    if world.straining() {
        return Some("TOO DEEP: THE HULL STRAINS");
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
    None
}

/// The end of the dive: how it ended, each line it earned, the total and the
/// bank, and the dials as they were.
fn payoff_screen(payoff: &Payoff, dives: u32, d: &mut DrawList) {
    let center = |text: &str| ((CANVAS_W as f32 - text.len() as f32 * 8.0) / 2.0).floor();
    let (title, title_color, note) = match payoff.ending {
        Ending::Surfaced => ("SURFACED", HULL_LIGHT, "SOLD AT THE BARGE"),
        Ending::OutOfAir => ("OUT OF AIR", BAG, "HAULED UP, THE HOLD LOST"),
        Ending::HullBreached => ("HULL BREACHED", BAG, "HAULED UP, THE HOLD LOST"),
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
