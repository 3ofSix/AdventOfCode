use crate::Day;

// The `new_day` helper inserts a line above each marker below. Keep them in place.
pub mod day01;
pub mod day02;
pub mod day03;
// MODS

/// Every implemented day, in order.
pub fn all() -> Vec<Box<dyn Day>> {
    vec![
        Box::new(day01::Day01),
        Box::new(day02::Day02),
        Box::new(day03::Day03),
        // DAYS
    ]
}
