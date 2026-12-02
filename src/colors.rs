//! The palette's colors the code draws with, by the names `assets/palette.txt`
//! gives them. A test checks each is a color of the palette.

use engine::prelude::*;

pub const INK: Color = Color::hex(0x0b1020);
pub const FOAM: Color = Color::hex(0xeef6f2);
pub const WATER_2: Color = Color::hex(0x14204a);
pub const WATER_3: Color = Color::hex(0x1a3464);
pub const WATER_4: Color = Color::hex(0x1f4f80);
pub const WATER_5: Color = Color::hex(0x277394);
pub const WATER_6: Color = Color::hex(0x3d9ea6);
pub const WATER_7: Color = Color::hex(0x8fd3bd);
pub const ROCK_LIGHT: Color = Color::hex(0x878d99);
pub const HULL: Color = Color::hex(0xe58b2a);
pub const HULL_LIGHT: Color = Color::hex(0xffd35c);
pub const RUST_DARK: Color = Color::hex(0x5c2434);
pub const RUST: Color = Color::hex(0xa8423a);
pub const RUST_LIGHT: Color = Color::hex(0xe07a52);
pub const BAG: Color = Color::hex(0xe0527a);
pub const BAG_LIGHT: Color = Color::hex(0xff9eb0);
pub const STONE: Color = Color::hex(0xc4b5ad);
pub const STONE_LIGHT: Color = Color::hex(0xf2e8d5);
pub const SILT_DARK: Color = Color::hex(0x6b5a52);
pub const SILT: Color = Color::hex(0xa18b6c);
pub const SILT_LIGHT: Color = Color::hex(0xd6c394);
pub const KELP: Color = Color::hex(0x3c8a4e);
pub const KELP_LIGHT: Color = Color::hex(0x9ad15c);
pub const GLOW: Color = Color::hex(0x7df9ff);

/// Every color above, with its name in the palette.
pub const ALL: [(&str, Color); 24] = [
    ("ink", INK),
    ("foam", FOAM),
    ("water_2", WATER_2),
    ("water_3", WATER_3),
    ("water_4", WATER_4),
    ("water_5", WATER_5),
    ("water_6", WATER_6),
    ("water_7", WATER_7),
    ("rock_light", ROCK_LIGHT),
    ("hull", HULL),
    ("hull_light", HULL_LIGHT),
    ("rust_dark", RUST_DARK),
    ("rust", RUST),
    ("rust_light", RUST_LIGHT),
    ("bag", BAG),
    ("bag_light", BAG_LIGHT),
    ("stone", STONE),
    ("stone_light", STONE_LIGHT),
    ("silt_dark", SILT_DARK),
    ("silt", SILT),
    ("silt_light", SILT_LIGHT),
    ("kelp", KELP),
    ("kelp_light", KELP_LIGHT),
    ("glow", GLOW),
];
