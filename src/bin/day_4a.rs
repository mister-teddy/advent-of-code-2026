use advent_of_code_2026::get_input;

fn required_instruction(barcode: &str) -> usize {
    for res in 1..barcode.len() {
        if is_valid(&barcode, res) {
            return res;
        }
    }
    return barcode.len();
}

fn is_valid(barcode: &str, res: usize) -> bool {
    // ??bg?v??
    // We try to shift all i % 4 positions into ?
    // Then we check if all i % 4 positions are the same
    let mut pattern: Vec<char> = barcode.chars().collect();
    for i in 0..barcode.len() {
        let pos = i % res;
        if barcode.chars().nth(i).unwrap() != pattern[pos] {
            if pattern[pos] == '?' {
                pattern[pos] = barcode.chars().nth(i).unwrap();
            } else if pattern[i] == '?' {
                pattern[i] = pattern[pos];
                continue;
            } else {
                return false;
            }
        }
    }
    return true;
}

fn main() {
    let mut res = 0;
    for barcode in get_input().lines() {
        res += required_instruction(barcode);
    }
    println!("{}", res);
}
