//! The HUD, drawn after the lights so it never dims: the sub's dials, the load's
//! readouts, a hint of what the buttons do now, and the payoff once the dive
//! has ended. `w` is a readout, `Y` caution and `b` danger.

use engine::prelude::*;

use crate::colors::*;
use crate::dive::{Ending, Payoff};
use crate::load::Work;
use crate::{Fate, World};

/// The column of panels at the top right.
const PANEL_X: f32 = 186.0;
const PANEL_W: f32 = 132.0;
const LINE: f32 = 10.0;
const HINT_Y: f32 = 168.0;

/// Under this share of the hull it reads as danger.
const HULL_DANGER: f32 = 0.3;

/// The lines of the dials' panel.
const DIALS: usize = 5;

/// The payoff screen.
const PAYOFF: Rect = Rect::new(28.0, 20.0, 264.0, 138.0);

pub fn draw(world: &World, d: &mut DrawList) {
    match &world.payoff {
        Some(payoff) => payoff_screen(payoff, world.career.dives, d),
        None => {
            dials(world, d);
            load(world, d);
            if let Some(hint) = hint(world) {
                let w = hint.len() as f32 * 8.0;
                let pos = vec2(((CANVAS_W as f32 - w) / 2.0).floor(), HINT_Y);
                d.rect(
                    Rect::new(pos.x - 3.0, pos.y - 2.0, w + 5.0, 12.0),
                    INK.with_alpha(190),
                )
                .tag("hud", 6);
                d.text(pos, hint, FOAM).tag("hud", 7);
            }
        }
    }
}

/// A panel of lines at the top right, from `y`.
fn panel(d: &mut DrawList, y: f32, lines: &[(String, Color)], id: u32) {
    let h = lines.len() as f32 * LINE + 4.0;
    d.rect(Rect::new(PANEL_X, y, PANEL_W, h), INK.with_alpha(190))
        .tag("hud", id);
    for (i, (text, color)) in lines.iter().enumerate() {
        let pos = vec2(PANEL_X + 4.0, y + 4.0 + i as f32 * LINE);
        d.text(pos, text.clone(), *color)
            .tag("hud", id + 1 + i as u32);
    }
}

/// The sub's dials: depth, air, hull, the hold and the airlift.
fn dials(world: &World, d: &mut DrawList) {
    let readout = world.readout();
    let low = world.tuning.dive.low_air;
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
    let hold_color = if readout.cargo >= readout.slots {
        HULL_LIGHT
    } else {
        FOAM
    };
    let suction_color = if world.airlift.scouring {
        BAG
    } else if readout.suction > 0.0 {
        HULL_LIGHT
    } else {
        FOAM
    };
    let lines = [
        (
            format!("DEPTH {:4.1} m", readout.sub_depth.max(0.0)),
            depth_color,
        ),
        (format!("AIR   {:3.0} %", readout.air * 100.0), air_color),
        (format!("HULL  {:3.0} %", readout.hull * 100.0), hull_color),
        (
            format!("HOLD  {}/{}", readout.cargo, readout.slots),
            hold_color,
        ),
        (
            format!("SUCK  {:3.0} %", readout.suction * 100.0),
            suction_color,
        ),
    ];
    panel(d, 2.0, &lines, 20);
}

/// The load's readouts while the relic is in the water, and its fate after.
fn load(world: &World, d: &mut DrawList) {
    let y = 4.0 + DIALS as f32 * LINE + 6.0;
    match world.relic.fate {
        Some(Fate::Recovered { condition, .. }) => {
            let line = format!("RELIC ABOARD {condition:3.0}%");
            panel(d, y, &[(line, HULL_LIGHT)], 30);
        }
        Some(Fate::Destroyed { .. }) => {
            panel(d, y, &[("RELIC BROKEN".to_string(), BAG)], 30);
        }
        None => {
            let readout = world.readout();
            let tuning = &world.tuning;
            let load = match readout.load_depth {
                Some(depth) => format!("LOAD {:5.1} m", depth.max(0.0)),
                None => "LOAD   --   ".to_string(),
            };
            let lift_color = if readout.lift >= readout.weight {
                HULL_LIGHT
            } else {
                FOAM
            };
            // Under a twentieth it reads as still, and never as -0.0.
            let rate = if readout.ascent_rate.abs() < 0.05 {
                0.0
            } else {
                readout.ascent_rate
            };
            let rate_color = if rate.abs() > tuning.crane.safe_rate {
                BAG
            } else if rate.abs() > 0.7 * tuning.crane.safe_rate {
                HULL_LIGHT
            } else {
                FOAM
            };
            let condition_color = if readout.condition < 100.0 { BAG } else { FOAM };
            let mut lines = vec![
                (load, FOAM),
                (
                    format!("LIFT {:3.0}/{:3.0} kg", readout.lift, readout.weight),
                    lift_color,
                ),
                (format!("RATE {rate:+5.1} m/s"), rate_color),
                (format!("COND {:3.0} %", readout.condition), condition_color),
            ];
            if let (Some(tilt), Some(most)) = (readout.tilt, world.relic_kind().max_tilt) {
                let color = if tilt > most {
                    BAG
                } else if tilt > 0.6 * most {
                    HULL_LIGHT
                } else {
                    FOAM
                };
                lines.push((format!("TILT {:3.0} DEG", tilt.to_degrees()), color));
            }
            lines.push(if world.crane.hooked {
                ("ON THE HOOK".to_string(), HULL_LIGHT)
            } else {
                (format!("BAGS {}/{}", readout.bags, readout.bag_slots), FOAM)
            });
            panel(d, y, &lines, 30);
        }
    }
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
