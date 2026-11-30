//! The pressure model of a lift bag, as `docs/design.md` has it: plain functions
//! of numbers, with no state.
//!
//! A bag holds an amount of air in surface litres. Under pressure the air takes
//! less room, and the room it takes is the bag's lift, a kilogram a litre. So a
//! bag that rises grows, and lifts more, until it is full and the rest spills.

/// The pressure at a depth in meters, in atmospheres: one at the surface and one
/// more every 10 m. Above the surface it is one.
pub fn pressure(depth_m: f32) -> f32 {
    1.0 + depth_m.max(0.0) / 10.0
}

/// The litres a bag of `v_max` litres holds, of `air` surface litres at a
/// pressure. It is also its lift in kilograms.
pub fn volume(air: f32, pressure: f32, v_max: f32) -> f32 {
    (air / pressure).min(v_max)
}

/// The most air, in surface litres, a bag of `v_max` litres holds at a pressure.
/// Air beyond it spills.
pub fn capacity(pressure: f32, v_max: f32) -> f32 {
    v_max * pressure
}
