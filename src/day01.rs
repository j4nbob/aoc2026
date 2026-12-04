//Advent of Code 2026, Rust Edition|j4nbob|December 2026
use crate::util;
use std::collections::HashMap;

pub fn solve() {
    println!("Day 01:");
    let (first, second) = part1();
    println!("part1/daSum={}", first);
    println!("part2/daSum={}", second);
}

fn part1() -> (i32, i32) {
    let input: String = util::read_input("inputs/day01/part2.txt");
    let numbers = util::parse_string_to_ints(&input);
    let mut apparatuses: HashMap<i32, i32> = HashMap::new();
    for number in numbers {
        let count: &mut i32 = apparatuses
            .entry(number)
            .and_modify(|c| *c += 1)
            .or_insert(1);
        util::emit_day01_event(util::Day01VisualEvent::NumberCounted {
            value: number,
            count: *count,
        });
    }

    let mut key_counts: Vec<(i32, i32)> = apparatuses.into_iter().collect();
    key_counts.sort_unstable_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    if key_counts.len() < 3 {
        return (0, 0);
    }

    let first: i32 = key_counts[0].0 * key_counts[1].0 * key_counts[2].0;
    util::emit_day01_event(util::Day01VisualEvent::HighlightTrees {
        values: [key_counts[0].0, key_counts[1].0, key_counts[2].0],
    });

    let len: usize = key_counts.len();
    let second = key_counts[len - 1].0 * key_counts[len - 2].0 * key_counts[len - 3].0;
    util::emit_day01_event(util::Day01VisualEvent::LowlightTrees {
        values: [
            key_counts[len - 1].0,
            key_counts[len - 2].0,
            key_counts[len - 3].0,
        ],
    });
    (first, second)
}
