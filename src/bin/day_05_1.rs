use std::collections::HashSet;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut buttons = HashSet::new();

    for part in input.split('[').skip(1) {
        if let Some(button) = part.split(']').next()
            && !button.is_empty()
        {
            buttons.insert(button);
        }
    }

    let mut reachable = HashSet::new();
    let mut current = HashSet::new();

    reachable.insert(0u64);
    current.insert(0u64);

    for _ in 0..3 {
        let mut next = HashSet::new();

        for &value in &current {
            for &button in &buttons {
                let result = if button == "oct" {
                    format!("{:o}", value).parse::<u64>().unwrap()
                } else if button == "bksp" {
                    value / 10
                } else if let Some(n) = button.strip_prefix('*') {
                    value * n.parse::<u64>().unwrap()
                } else if let Some(n) = button.strip_prefix('/') {
                    value / n.parse::<u64>().unwrap()
                } else if button.contains("->") {
                    let (a, b) = button.split_once("->").unwrap();

                    value.to_string().replace(a, b).parse::<u64>().unwrap()
                } else {
                    let n = button.parse::<u64>().unwrap();

                    if value == 0 {
                        n
                    } else {
                        value * 10u64.pow(n.to_string().len() as u32) + n
                    }
                };

                next.insert(result);
                reachable.insert(result);
            }
        }

        current = next;
    }

    println!("{}", reachable.iter().sum::<u64>());
}
