use crate::Day;
use std::collections::HashMap;

pub struct Day01;

/// Parse one number per line and return (value, count) pairs,
/// sorted by count in ascending order.
fn counts_ascending(input: &str) -> Vec<(u32, u32)> {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    for line in input.lines() {
        *counts.entry(line.trim().parse().unwrap()).or_default() += 1;
    }
    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_by_key(|&(value, count)| (count, value));
    entries
}

/// Multiply the values of the first three entries.
fn product_of_three<'a>(entries: impl Iterator<Item = &'a (u32, u32)>) -> u64 {
    entries.take(3).map(|&(value, _)| u64::from(value)).product()
}

impl Day for Day01 {
    fn number(&self) -> u8 {
        1
    }


    /// Part 1: Find the three most common numbers in the input and return their product

    fn part1(&self, input: &str) -> String {
        let entries = counts_ascending(input);
        let product: u64 = product_of_three(entries.iter().rev());
        format!("Product of top three: {}", product)
    }

    /// Part 2: Find the three least common numbers in the input and return their product

    fn part2(&self, _input: &str) -> String {
        let entries = counts_ascending(_input);
        let product: u64 = product_of_three(entries.iter());
        format!("Product of bottom three: {}", product)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day01/example1.txt");
    const REAL: &str = include_str!("../../inputs/day01/input.txt");

    #[test]
    fn part1_example() {
        assert_eq!(Day01.part1(EXAMPLE), "Product of top three: 186276");
    }

    #[test]
    fn part1_real() {
        assert_eq!(Day01.part1(REAL), "Product of top three: 76923790");
    }

    #[test]
    fn part2_real() {
            assert_eq!(Day01.part2(REAL), "Product of bottom three: 117046800");
    }
}
