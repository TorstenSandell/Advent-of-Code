use std::{cmp::min, io::{self, BufRead}};

static WILDCARD: char = '?';


fn try_instruction_length(len: usize, barcode: &Vec<char>) -> bool {
    let mut instruction: Vec<char> = vec![WILDCARD; len];
    for i in (0..barcode.len()).step_by(len) {
        for j in 0..min(len, barcode.len() - i) {
            if instruction[j] == WILDCARD {
                instruction[j] = barcode[i+j];
            }
            else if barcode[i+j] != WILDCARD && barcode[i+j] != instruction[j] {
                return false
            }
        }
    }
    true
}

fn instructions_needed(barcode: &Vec<char>) -> i32 {
    for i in 1..barcode.len()+1 {
        if try_instruction_length(i, barcode) {
            return i.try_into().unwrap()
        }
    };
    panic!("Failed calculating minimal instruction length for barcode: {}", String::from_iter(barcode))
}

fn main() {
    let stdin = io::stdin().lock();
    let mut codes: Vec<Vec<char>> = vec![];

    for (_, line) in stdin.lines().enumerate() {
        codes.push(line.unwrap().chars().collect());
    }

    let barcode: Vec<char> = codes.into_iter().flatten().collect();
    let total_instructions = instructions_needed(&barcode);

    println!("{}", total_instructions);
}