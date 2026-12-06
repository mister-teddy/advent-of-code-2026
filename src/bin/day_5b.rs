use std::collections::HashSet;

use advent_of_code_2026::get_input;

fn main() {
    let mut possibilities = HashSet::new();
    let input = get_input();
    let buttons = input.split(" ").collect();
    explore(&mut possibilities, &buttons, &mut vec![]);
    println!("{}", possibilities.iter().sum::<usize>());
}

fn explore<'a>(
    possibilities: &mut HashSet<usize>,
    buttons: &Vec<&'a str>,
    sequence: &mut Vec<&'a str>,
) {
    for button in buttons {
        sequence.push(button);
        let res = process(sequence.clone());
        if !possibilities.contains(&res) && res <= 9999 {
            possibilities.insert(res);
            explore(possibilities, buttons, sequence);
        }
        sequence.pop();
    }
}

fn process(instructions: Vec<&str>) -> usize {
    let mut s = "0".to_string();
    for instruction in instructions {
        match instruction {
            "[bksp]" => {
                bksp(&mut s);
            }
            "[oct]" => {
                oct(&mut s);
            }
            _ => {
                if instruction.contains("->") {
                    replace(&mut s, instruction);
                } else if instruction.starts_with("[*") {
                    multiply(&mut s, instruction);
                } else if instruction.starts_with("[/") {
                    divide(&mut s, instruction);
                } else {
                    append(&mut s, instruction);
                }
            }
        }
    }
    return s.parse().unwrap();
}

fn divide(s: &mut String, instruction: &str) {
    let num: usize = instruction
        .strip_prefix("[/")
        .unwrap()
        .strip_suffix("]")
        .unwrap()
        .parse()
        .unwrap();
    *s = (s.parse::<usize>().unwrap() / num).to_string();
}

fn multiply(s: &mut String, instruction: &str) {
    let num: usize = instruction
        .strip_prefix("[*")
        .unwrap()
        .strip_suffix("]")
        .unwrap()
        .parse()
        .unwrap();
    *s = (s.parse::<usize>().unwrap() * num).to_string();
}

fn replace(s: &mut String, instruction: &str) {
    if let Some((from, to)) = instruction
        .strip_prefix("[")
        .unwrap()
        .strip_suffix("]")
        .unwrap()
        .split_once("->")
    {
        *s = s.replace(from, to);
    }
}

fn oct(s: &mut String) {
    let mut res = String::new();
    let mut num: usize = s.parse().unwrap();
    while num > 0 {
        let c = char::from_digit((num % 8) as u32, 10).unwrap();
        res.insert(0, c);
        num /= 8;
    }
    if res == "" {
        res.push('0');
    }
    *s = res;
}

fn bksp(s: &mut String) {
    s.pop();
    if s == "" {
        s.push('0');
    }
}

fn append(s: &mut String, instruction: &str) {
    let c = instruction
        .strip_prefix("[")
        .unwrap()
        .strip_suffix("]")
        .unwrap();
    if s == "0" {
        s.pop();
    }
    s.push_str(c);
}
