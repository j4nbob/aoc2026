use std::collections::VecDeque;
use std::fs;
use std::sync::{Mutex, OnceLock};

#[derive(Debug, Clone)]
pub enum Day01VisualEvent {
    NumberCounted { value: i32, count: i32 },
    HighlightTrees { values: [i32; 3] },
    LowlightTrees { values: [i32; 3] },
}

static DAY01_EVENT_QUEUE: OnceLock<Mutex<VecDeque<Day01VisualEvent>>> = OnceLock::new();


pub fn read_input(file_path: &str) -> String {
    fs::read_to_string(file_path).unwrap_or_else(|_| panic!("Failed to read file: {}", file_path))
}

pub fn parse_string_to_ints(input: &str) -> Vec<i32> {
    input
        .split_whitespace()
        .filter_map(|s| s.parse::<i32>().ok())
        .collect()
}



fn day01_queue() -> &'static Mutex<VecDeque<Day01VisualEvent>> {
    DAY01_EVENT_QUEUE.get_or_init(|| Mutex::new(VecDeque::new()))
}

pub fn emit_day01_event(event: Day01VisualEvent) {
    if let Ok(mut queue) = day01_queue().lock() {
        queue.push_back(event);
    }
}

pub fn drain_day01_events() -> Vec<Day01VisualEvent> {
    if let Ok(mut queue) = day01_queue().lock() {
        return queue.drain(..).collect();
    }

    Vec::new()
}
