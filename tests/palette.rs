//! The palette: its materials are ramps that run dark to light, which the
//! engine's shading, shadows and depth steps rely on.

use engine::assets::Assets;
use engine::prelude::*;
use reclaimer::World;

/// The brightness of a color, in thousandths of a channel.
fn luma(color: Color) -> u32 {
    299 * u32::from(color.r) + 587 * u32::from(color.g) + 114 * u32::from(color.b)
}

fn assets() -> &'static Assets {
    match Assets::of::<World>() {
        Ok(assets) => assets,
        Err(errors) => panic!("assets:\n{errors}"),
    }
}

#[test]
fn the_palette_has_a_ramp_for_each_material() {
    let names: Vec<&str> = assets()
        .palette()
        .ramps()
        .iter()
        .map(|ramp| ramp.name.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "water", "rock", "silt", "hull", "stone", "rust", "bag", "kelp"
        ]
    );
}

#[test]
fn every_ramp_runs_from_dark_to_light() {
    for ramp in assets().palette().ramps() {
        for (pair, keys) in ramp.colors.windows(2).zip(ramp.keys.windows(2)) {
            assert!(
                luma(pair[0]) < luma(pair[1]),
                "ramp `{}`: `{}` is not darker than `{}`",
                ramp.name,
                keys[0],
                keys[1]
            );
        }
    }
}

#[test]
fn the_water_ramp_has_a_shade_for_every_depth() {
    let palette = assets().palette();
    let water = palette
        .ramps()
        .iter()
        .find(|ramp| ramp.name == "water")
        .expect("a ramp named water");
    assert_eq!(water.keys, ['1', '2', '3', '4', '5', '6', '7']);
}

#[test]
fn every_color_the_code_draws_with_is_the_palette_s() {
    let palette = assets().palette();
    for (name, color) in reclaimer::colors::ALL {
        let swatch = (palette.swatches().iter()).find(|swatch| swatch.name == name);
        let swatch = swatch.unwrap_or_else(|| panic!("the palette has no color `{name}`"));
        assert_eq!(
            swatch.color, color,
            "`{name}` in src/colors.rs is not the palette's"
        );
    }
}
