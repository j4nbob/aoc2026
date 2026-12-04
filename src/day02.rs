//Advent of Code 2026, Rust Edition|j4nbob|December 2026
use crate::util;
use std::collections::HashMap;

pub fn solve() {
    println!("Day 02:");
    let first = part1();
    println!("part1/daSum={}", first);
    let second = part2();
    println!("part2/daSum={}", second);
}

fn create_color_map() -> HashMap<char, u8> {
    [('R', 0), ('O', 1), ('Y', 2), ('G', 3), ('B', 4), ('V', 5)]
        .into_iter()
        .collect()
}

fn jump_distance(from: u8, to: u8) -> u8 {
    let distance = (to + 6 - from) % 6;
    if distance == 0 {
        6
    } else {
        distance
    }
}

fn part1() -> i32 {
    let input: String = util::read_input("inputs/day02/part1.txt").to_ascii_uppercase();
    let map: HashMap<char, u8> = create_color_map();
    let mut numbers: Vec<(char, u8)> = Vec::new();
    for c in input.chars() {
        if let Some(&num) = map.get(&c) {
            numbers.push((c, num));
        }
    }

    let mut total_distance: i32 = 0;
    let mut current = 0;
    for (letter, to) in numbers {
        let distance = jump_distance(current, to);
        total_distance += distance as i32;
        crate::day02visuals::emit_jump_event(distance, total_distance, letter);
        current = to;
    }

    total_distance
}

fn part2() -> i32 {
    let input: String = util::read_input("inputs/day02/part1.txt").to_ascii_uppercase();
    let map: HashMap<char, u8> = create_color_map();

    let mut colors = [' '; 6];
    for (&letter, &index) in &map {
        colors[index as usize] = letter;
    }

    let mut remaining = [0usize; 6];

    for letter in input.chars() {
        if let Some(&color) = map.get(&letter) {
            remaining[color as usize] += 1;
        }
    }

    let mut current = 0;
    let mut rearranged = String::new();
    let mut total_distance = 0;

    while remaining.iter().any(|&count| count > 0) {
        let mut best: Option<(usize, u8)> = None;

        for next in 0..6 {
            if remaining[next] == 0 {
                continue;
            }

            let distance = jump_distance(current, next as u8);
            if best.is_none_or(|(_, best_distance)| distance > best_distance) {
                best = Some((next, distance));
            }
        }

        let (next, distance) = best.expect("yuck, no next color");
        remaining[next] -= 1;
        current = next as u8;
        rearranged.push(colors[next]);
        total_distance += i32::from(distance);
    }

    //println!("greedy debug:{}", rearranged);
    total_distance
}
