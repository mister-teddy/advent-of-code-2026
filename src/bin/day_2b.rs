use core::iter::Iterator;
use advent_of_code_2026::get_input;

fn main() {
    let input = get_input();
    let pattern: Vec<char> = "roygbv".chars().collect();
    // How many character each input has
    let mut count:Vec<usize> = pattern.iter().map(|p| input.chars().filter(|c| c==p).count()).collect();
    let mut distance = 0;
    while count.iter().sum::<usize>() > 0 {
        let mut furthest = pattern.len();
        while count[(distance + furthest)%pattern.len()] == 0 {
            furthest -=1;
        }
        distance += furthest;
        count[distance%pattern.len()] -=1;
    }
    println!("{}", distance);
}
