use core::cmp::Reverse;
use std::collections::HashMap;

use advent_of_code_2026::get_input;

fn main() {
    let input = get_input();
    let mut occurences = HashMap::new();
    for line in input.lines() {
        let num: usize = line.parse().unwrap();
        occurences
            .entry(num)
            .and_modify(|counter| *counter += 1)
            .or_insert(0);
    }
    let mut sorted: Vec<(&usize, &usize)> = occurences.iter().collect();
    sorted.sort_by_key(|&(_, occurence)| Reverse(occurence));
    println!("{}", sorted[0].0 * sorted[1].0 * sorted[2].0);
}
