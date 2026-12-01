pub mod days;
pub mod input;

/// One Advent of Code day. Each day is a unit struct implementing this trait.
///
/// Solutions take the raw input text (`&str`) rather than a path, so they can be
/// unit-tested with inline strings and never care where the text came from.
pub trait Day {
    /// Day number, 1..=25.
    fn number(&self) -> u8;
    fn part1(&self, input: &str) -> String;
    fn part2(&self, input: &str) -> String;
}
