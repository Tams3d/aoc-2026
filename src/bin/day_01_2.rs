use std::{
    collections::HashMap,
    io::{self, BufRead},
};

fn main() {
    let mut ids: HashMap<i64, i64> = HashMap::new();

    for line in io::stdin().lock().lines() {
        let Ok(line) = line else {
            break;
        };

        if line.is_empty() {
            break;
        }

        let line: i64 = line.parse().unwrap();

        ids.entry(line)
            .and_modify(|counter| *counter += 1)
            .or_insert(1);
    }

    let mut sorted: Vec<_> = ids.iter().collect();
    sorted.sort_by(|a, b| a.1.cmp(b.1));

    let mut res: i64 = 1;

    for (key, _) in sorted.iter().take(3) {
        res *= **key;
    }

    println!("{res}");
}
