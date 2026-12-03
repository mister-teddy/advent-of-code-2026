use core::{cmp::Reverse, iter::Iterator};
use std::collections::HashMap;

use advent_of_code_2026::get_input;

fn main() {
    let input = get_input();
    let pattern: Vec<char> = "roygbv".chars().collect();
    let mut i = 0;
    let mut distance = 0;
    for c in input.chars() {
        i += 1;
        while pattern[i % pattern.len()] != c {
            distance += 1;
            i = i + 1;
        }
        distance += 1;
    }
    println!("{}", distance);
}
