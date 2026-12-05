// Advent of Code 2026, Rust Edition | j4nbob | December 2026
use crate::util;
use std::collections::HashSet;

pub fn solve() {
    println!("Day 03:");
    let first = part1();
    println!("part1/daSum={first}");
    let second = part2();
    println!("part2/daSum={second}");
}

fn part1() -> i32 {
    let input: String = util::read_input("inputs/day03/part1.txt");
    let trees: Vec<(usize, usize)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(
                move |(x, c)| {
                    if c == '#' {
                        Some((x, y))
                    } else {
                        None
                    }
                },
            )
        })
        .collect();

    let width = input.lines().map(str::len).max().unwrap_or(0);
    let height = input.lines().count();
    crate::day03visuals::emit_map(trees.clone(), width, height);

    let tree_set: HashSet<(usize, usize)> = trees.iter().copied().collect(); // HashSet for quick lookups
    let mut total_squares: i32 = 0;

    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let (row_a, col_a) = trees[i];
            let (row_b, col_b) = trees[j];

            if row_a != row_b {
                continue; // two trees same row
            }

            let left = col_a.min(col_b);
            let right = col_a.max(col_b);
            let side = right - left;

            if side == 0 {
                continue;
            }

            if let Some(bottom_row) = row_a.checked_add(side) {
                if tree_set.contains(&(bottom_row, left)) && tree_set.contains(&(bottom_row, right))
                {
                    //println!("Found square with side length {side}");
                    //println!("Square: ({row_a}, {left}), ({row_a}, {right}), ({bottom_row}, {left}), ({bottom_row}, {right}); len {side}");
                    crate::day03visuals::emit_square([(row_a, left),(row_a, right),(bottom_row, left),(bottom_row, right),]);
                    total_squares += 1;
                }
            }
        }
    }

    return total_squares;
}

fn part2() -> i32 {
    0
}
