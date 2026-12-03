use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let rows = grid.len() as isize;
    let cols = grid[0].len() as isize;

    let mut count = 0;

    for r in 0..rows {
        for c in 0..cols {
            if grid[r as usize][c as usize] != '#' {
                continue;
            }

            for br in 0..rows {
                for bc in 0..cols {
                    if grid[br as usize][bc as usize] != '#' || (r == br && c == bc) {
                        continue;
                    }

                    let dr = br - r;
                    let dc = bc - c;

                    let cr = r - dc;
                    let cc = c + dr;

                    let drow = br - dc;
                    let dcol = bc + dr;

                    if cr >= 0
                        && cr < rows
                        && cc >= 0
                        && cc < cols
                        && drow >= 0
                        && drow < rows
                        && dcol >= 0
                        && dcol < cols
                        && grid[cr as usize][cc as usize] == '#'
                        && grid[drow as usize][dcol as usize] == '#'
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("{}", count / 4);
}
