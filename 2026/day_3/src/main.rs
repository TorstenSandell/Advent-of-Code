use std::{cmp::min, io::{self, BufRead}, println};

type Grid<'a> = Vec<Vec<char>>;
static TREE: char = '#';

fn try_square(pos_x: usize, pos_y: usize, delta_x: usize, delta_y: usize, grid: &Grid) -> bool {
    grid[pos_y][pos_x] == TREE &&
    grid[pos_y + delta_y][pos_x + delta_x] == TREE &&
    grid[pos_y + delta_y + delta_x][pos_x + delta_x - delta_y] == TREE &&
    grid[pos_y + delta_x][pos_x - delta_y] == TREE
}

fn count_squares_for_tree(pos_x: usize, pos_y: usize, grid: &Grid) -> i32 {
    let edge_distance_x = grid[pos_y].len() - pos_x;
    let edge_distance_y = grid.len() - pos_y;
    let maxdelta_y = min(edge_distance_y, pos_x + 1);

    let mut count = 0;
    for delta_y in 0..maxdelta_y {
        let maxdelta_x = min(edge_distance_x, edge_distance_y - delta_y);
        for delta_x in 1..maxdelta_x {
            if try_square(pos_x, pos_y, delta_x, delta_y, grid) {
                count += 1;
            }
        }
    }
    count
}

fn count_squares(grid: &Grid) -> i32 {
    let mut count = 0;
    for (pos_y, row) in grid.iter().enumerate() {
        for (pos_x, topleft) in row.iter().enumerate() {
            if *topleft != TREE {
                continue;
            }
            count += count_squares_for_tree(pos_x, pos_y, grid);
        }
    }
    count
}

fn main() {
    let stdin = io::stdin().lock();
    let mut grid: Grid = vec![];

    for (_, line) in stdin.lines().enumerate() {
        grid.push(line.unwrap().chars().collect());
    }

    let result = count_squares(&grid);
    println!("{}", result);
}
