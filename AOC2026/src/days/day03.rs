use std::collections::HashSet;

use crate::Day;

pub struct Day03;

fn parse(input: &str) -> HashSet<(i32, i32)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(row, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, c)| c == '#')
                .map(move |(col, _)| (row as i32, col as i32))
        })
        .collect()
}

// my Version 
// fn count_squares(trees: &HashSet<(i32, i32)>) -> usize {
//     // Remember every element in the set is a tree. So loop over the set.
//     // For each tree check right to get the distance (d) to the next tree.
//     // Check the other two corners. (row + d, col) and (row + d, col + d) to see if they are trees. If so, increment the count.
//     let mut count = 0;
//     for &(row, col) in trees {
//         for &(r2, next_col) in trees {
//             if r2 == row && next_col > col {
//                 let xd = next_col - col;
//                 if trees.contains(&(row + xd, col))
//                     && trees.contains(&(row + xd, col + xd))
//                 {
//                     count += 1;
//                 }
//             }
//         }
//     }
//     count
// }

/// The outer map turns each hash into "how many squares have this hash as their top-left corner"
/// and sum adds those up. Inside, the first filter keeps the hashes to the right on the same row.
/// The second filter keeps those whose bottom corners exist, and count counts the survivors. 

// Rule of thumb for iterator chains
// Ask "do I want one item or all items that satisfy this?". min, max, find and next give you one.
// filter followed by count, sum or collect works across all of them.
fn count_squares(trees: &HashSet<(i32, i32  )>) -> usize {
    trees
        .iter()
        .map(|&(row, col)| {
            trees
                .iter()
                .filter(|&&(r, c)| r == row && c > col)
                .filter(|&&(_, c)| {
                    let xd = c - col;
                    trees.contains(&(row + xd, col)) && trees.contains(&(row + xd, c))
                })
                .count()
        })
        .sum()
}

/// Part 1: Count the number of squares formed by trees in a grid represented by a set of coordinates.
/// Part 2: Count the number of squares formed by trees in a grid as in Part 1, alos include rotated squares.
/// Do this thinking about vectors
/// so if points A (2,0) and B (6,2).  Vector V = B - A = (4,2).
/// Rotate 90 degress (-2,4).
/// So the other two corners are C = A + (-2,4) = (0,4) and D = B + (-2,4) = (4,6).
/// Check if C and D are in the set of trees.  If so, increment the count.
/// Do this for every tree. This will count each square four times, so divide the final count by 4.

fn count_squares_as_vectors(trees: &HashSet<(i32, i32)>) -> usize {
    let mut count = 0;
    for &(r1, c1) in trees {
        for &(r2, c2) in trees {
            if (r1, c1) == (r2, c2) {
                continue;
            }
            let (dr, dc) = (r2 - r1, c2 - c1);
            let (dr_rot, dc_rot) = (-dc, dr);
            if trees.contains(&(r1 + dr_rot, c1 + dc_rot))
            && trees.contains(&(r2 + dr_rot, c2 + dc_rot))
            {
                count += 1;
            }
        }
    }
    count / 4
}


impl Day for Day03 {
    fn number(&self) -> u8 {
        3
    }

    fn part1(&self, input: &str) -> String {
        let trees = parse(input);
        format!("Number of squares: {}", count_squares(&trees))
    }

    fn part2(&self, input: &str) -> String {
        let trees = parse(input);
        format!("Number of squares: {}", count_squares_as_vectors(&trees))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day03/example1.txt");
    // part1 real answer: 264
    // part2 real answer: 941
    #[test]
    #[ignore = "fill in the expected example answer, then remove this"]
    fn part1_example() {
        assert_eq!(Day03.part1(EXAMPLE), "");
    }

    #[test]
    #[ignore = "fill in the expected example answer, then remove this"]
    fn part2_example() {
        assert_eq!(Day03.part2(EXAMPLE), "");
    }
}
