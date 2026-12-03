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
    for i in 0..grid.len() {
        for j in 0..grid[0].len() {
            if grid[i][j] {
                for k in i + 1..grid.len() {
                    let l = j + k - i;
                    if l < grid[0].len() && grid[i][l] && grid[k][j] && grid[k][l] {
                        res += 1;
                    }
                }
            }
        }
    }

    println!("{}", res);
}
