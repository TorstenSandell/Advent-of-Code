use std::{collections::HashMap, io::{self}, sync::LazyLock, println};

static START_POINT: char = 'r';

static TRAIL: LazyLock<HashMap<char, i32>> = LazyLock::new(|| {
    HashMap::from([
            ('o', 1),
            ('y', 2),
            ('g', 3),
            ('b', 4),
            ('v', 5),
            ('r', 6),
    ])
});

fn step_length(prev: char, next: char) -> i32 {
    let len: i32 = TRAIL.len().try_into().unwrap();
    if prev == next {
        return len
    }
    (TRAIL[&next] - TRAIL[&prev] + len) % len
}

fn program_length(instructions: String) -> i32 {
    let mut prev = START_POINT;
    let mut total = 0;
    for next in instructions.chars() {
        total += step_length(prev, next);
        prev = next;
    }
    total
}

fn sort_steps(instructions: String) -> String {
    let mut steps: Vec<char> = instructions.chars().collect();
    steps.sort_by_key(|s| TRAIL[s] * -1);
    steps.into_iter().collect()
}

fn main() {
    let instructions = io::stdin()
        .lines()
        .next()
        .unwrap().unwrap();

    let steps = sort_steps(instructions);
    let result = program_length(steps);
    println!("{}", result);
}
