use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let mut count = 0;

    for row in 0..rows {
        for col in 0..cols {
            if grid[row][col] != '#' {
                continue;
            }

            let max_dist = (rows - row - 1).min(cols - col - 1);

            for d in 1..=max_dist {
                if grid[row][col + d] == '#'
                    && grid[row + d][col] == '#'
                    && grid[row + d][col + d] == '#'
                {
                    count += 1;
                }
            }
        }
    }

    println!("{count}");
}
