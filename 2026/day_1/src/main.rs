use std::{collections::HashMap, io::{self, BufRead, Error}, println};


fn count_ids(data: Vec<i32>) -> HashMap<i32, i32> {
    let mut counts = HashMap::new();

    for id in data {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

fn counts_sorted(counts: HashMap<i32, i32>) -> Vec<(i32, i32)> {
    let mut sorted: Vec<(i32, i32)> = counts.into_iter().collect();
    sorted.sort_by_key(|&(_, value)| value);
    sorted
}

fn get_result(sorted: Vec<(i32, i32)>) -> i32 {
    println!("{}: {}", sorted[0].0, sorted[0].1);
    println!("{}: {}", sorted[1].0, sorted[1].1);
    println!("{}: {}", sorted[2].0, sorted[2].1);
    sorted[0].0 * sorted[1].0 * sorted[2].0
}

fn main() -> Result<(), Error> {
    let stdin = io::stdin().lock();
    let mut data: Vec<i32> = vec![];

    for (_, line) in stdin.lines().enumerate() {
        let id = line?;
        data.push(id.parse::<i32>().unwrap());
    }

    let counts = count_ids(data);
    let sorted = counts_sorted(counts);
    let result = get_result(sorted);
    println!("{}", result);
    Ok(())
}
