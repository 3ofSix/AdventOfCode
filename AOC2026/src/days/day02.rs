use crate::Day;

pub struct Day02;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v' ];

fn waypoint_index(c: char) -> Option<usize> {
    WAYPOINTS.iter().position(|&w| w == c)
}

fn rank(c: &char) -> usize {
    // r -> 0, v -> 1, b -> 2, g -> 3, y -> 4, o -> 5 , unknown -> n (last)
    let n = WAYPOINTS.len();
    waypoint_index(*c).map_or(n, |p| (n - p) % n)
}
     
fn calculate_distance(chars: impl IntoIterator<Item = char>) -> u32 {
    let n = WAYPOINTS.len();
    let mut current: usize = 0;
    let mut total: u32 = 0;

    for index in chars.into_iter().filter_map(waypoint_index) {
        total += if index > current { index as u32 - current as u32 } else { index as u32 + n as u32 - current as u32 };
        current = index;
    }

    total
}

impl Day for Day02 {
    fn number(&self) -> u8 {
        2
    }

    fn part1(&self, input: &str) -> String {  
        let total = calculate_distance(input.chars());
        format!("Total distance: {}", total)
    }

    fn part2(&self, input: &str) -> String {
        let mut chars: Vec<char> = input.chars().collect();
        // sort the vector by rank
        chars.sort_by_key(rank);
        let total_distance = calculate_distance(chars);             
        format!("Total Distance: {}", total_distance)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day02/example1.txt");
    // part1 real answer: 3577
    // part2 real answer: 5947 

    #[test]
    #[ignore = "fill in the expected example answer, then remove this"]
    fn part1_example() {
        assert_eq!(Day02.part1(EXAMPLE), "");
    }

    #[test]
    #[ignore = "fill in the expected example answer, then remove this"]
    fn part2_example() {
        assert_eq!(Day02.part2(EXAMPLE), "");
    }
}   