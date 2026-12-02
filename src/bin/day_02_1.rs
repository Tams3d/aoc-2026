use std::{
    collections::HashMap,
    io::{self, Read},
};

fn main() {
    let colors: HashMap<char, i64> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut input = String::new();
    io::stdin().lock().read_to_string(&mut input).unwrap();
    let input = input.trim();

    let mut curr = 0;
    let mut total = 0;

    for ch in input.chars() {
        let target = colors[&ch];
        let mut dist = (target - curr + 6) % 6;
        if dist == 0 {
            dist = 6
        }
        total += dist;
        curr = target;
    }

    print!("{total}");
}
