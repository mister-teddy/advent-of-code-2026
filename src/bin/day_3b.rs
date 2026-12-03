use advent_of_code_2026::get_input;

fn get_input_as_grid() -> Vec<Vec<bool>> {
    let input = get_input();
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect::<Vec<bool>>())
        .collect()
}

fn main() {
    let mut res = 0;
    let grid = get_input_as_grid();
    for a in 0..grid.len() {
        for b in 0..grid[0].len() {
            if grid[a][b] {
                for c in a..grid.len() {
                    for d in b + 1..grid[0].len() {
                        if grid[c][d] {
                            // To make a square, the vertical distance of the "opposite" point should be
                            // equal to the horizontal distance and vice-versal
                            if a + d < b {
                                continue;
                            };
                            let e = a + d - b;
                            if b + a < c {
                                continue;
                            }
                            let f = b + a - c;
                            if c + d < b {
                                continue;
                            }
                            let g = c + d - b;
                            if d + a < c {
                                continue;
                            }
                            let h = d + a - c;
                            if e < grid.len()
                                && f < grid[0].len()
                                && g < grid.len()
                                && h < grid[0].len()
                                && grid[e][f]
                                && grid[g][h]
                            {
                                res += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    println!("{}", res);
}
