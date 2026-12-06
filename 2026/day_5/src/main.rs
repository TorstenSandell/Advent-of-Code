use std::{io::{self}, collections::{HashSet}, sync::LazyLock, println};
use regex::Regex;

static MAX_PERM_LEN: usize = 3;

static RE_APPEND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d)\]").unwrap());
static RE_MUL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[\*(\d)\]").unwrap());
static RE_DIV: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[/(\d)\]").unwrap());
static RE_REPL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[(\d)->(\d)\]").unwrap());
static RE_OCT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[oct\]").unwrap());
static RE_BKSP: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[bksp\]").unwrap());

fn build_perms_of_len<'a>(buttons: &Vec<&'a str>, len: usize) -> Vec<Vec<&'a str>> {
    let mut perms: Vec<Vec<&str>> = vec![];
    let n_buttons = buttons.len();
    let n_perms = n_buttons.pow(len.try_into().unwrap());

    for p in 0..n_perms {
        let mut perm: Vec<&str> = vec![""; len];
        for i in 0..len {
            perm[i] = buttons[(p / n_buttons.pow(i.try_into().unwrap())) % n_buttons];
        }
        perms.push(perm);
    }
    perms
}

fn build_perms<'a>(buttons: &Vec<&'a str>) -> Vec<Vec<&'a str>> {
    let mut perms: Vec<Vec<&str>> = vec![];
    for len in 1..MAX_PERM_LEN+1 {
        perms.append(&mut build_perms_of_len(buttons, len));
    }
    perms
}

fn append(value: i32, num: i32) -> i32 {
    value * 10 + num
}

fn as_int(num: &str) -> i32 {
    num.parse().unwrap()
}

fn replace(value: i32, from: &str, to: &str) -> i32 {
    value.to_string().replace(from, to).parse().unwrap()
}

fn oct(value: i32) -> i32 {
    format!("{:o}", value).parse().unwrap()
}

fn backspace(value: i32) -> i32 {
    value / 10
}

fn calculate_instruction(value: i32, instruction: &str) -> i32 {
    if let Some(caps) = RE_APPEND.captures(instruction) {
        append(value, as_int(&caps[1]))
    }
    else if let Some(caps) = RE_MUL.captures(instruction) {
        value * as_int(&caps[1])
    }
    else if let Some(caps) = RE_DIV.captures(instruction) {
        value / as_int(&caps[1])
    }
    else if let Some(caps) = RE_REPL.captures(instruction) {
        replace(value, &caps[1], &caps[2])
    }
    else if RE_OCT.is_match(instruction) {
        oct(value)
    }
    else if RE_BKSP.is_match(instruction) {
        backspace(value)
    }
    else {
        panic!("Found no match for {}", instruction)
    }
}

fn calculate_instruction_set(perm: Vec<&str>) -> i32 {
    let mut value: i32 = 0;
    for instruction in &perm {
        value = calculate_instruction(value, instruction);
    }
    // println!("Got: {} from set: {}", value, perm.concat());
    value
}

fn part_1(buttons: &Vec<&str>) {
    let perms = build_perms(buttons);
    let mut reachable: HashSet<i32> = HashSet::new();

    for perm in perms {
        reachable.insert(calculate_instruction_set(perm));
    }

    let result: i32 = reachable.iter().sum();
    println!("Part 1: {}", result);
}

fn calculate_value(value: i32, reachable: &mut HashSet<i32>, buttons: &Vec<&str>) {
    if reachable.contains(&value) {
        return;
    }
    reachable.insert(value);

    for instruction in buttons {
        let mut v = calculate_instruction(value, instruction);
        if v >= 10000 {
            v = value;
        }
        calculate_value(v, reachable, buttons);
    }
}

fn part_2(buttons: &Vec<&str>) {
    let mut reachable: HashSet<i32> = HashSet::new();

    calculate_value(0, &mut reachable, buttons);

    let result: i32 = reachable.into_iter().sum();
    println!("Part 2: {}", result)
}

fn main() {
    let input = io::stdin()
        .lines()
        .next()
        .unwrap().unwrap();

    let buttons: Vec<&str> = input.split_whitespace().collect();
    part_1(&buttons);
    part_2(&buttons);
}
