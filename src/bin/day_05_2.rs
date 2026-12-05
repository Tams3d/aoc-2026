use std::collections::HashSet;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let buttons: HashSet<String> = input.split_whitespace().map(|s| s.to_string()).collect();

    let mut reachable = HashSet::new();
    let mut current = vec![0u64];

    reachable.insert(0u64);

    while let Some(value) = current.pop() {
        for button in &buttons {
            let result = if button == "[oct]" {
                format!("{:o}", value).parse::<u64>().unwrap()
            } else if button == "[bksp]" {
                value / 10
            } else if button.starts_with("[*") {
                let n = button[2..button.len() - 1].parse::<u64>().unwrap();
                value * n
            } else if button.starts_with("[/") {
                let n = button[2..button.len() - 1].parse::<u64>().unwrap();
                value / n
            } else if button.contains("->") {
                let parts: Vec<&str> = button[1..button.len() - 1].split("->").collect();

                value
                    .to_string()
                    .replace(parts[0], parts[1])
                    .parse::<u64>()
                    .unwrap()
            } else {
                let n = button[1..button.len() - 1].parse::<u64>().unwrap();

                if value == 0 {
                    n
                } else {
                    value * 10u64.pow(n.to_string().len() as u32) + n
                }
            };

            if result <= 9999 && reachable.insert(result) {
                current.push(result);
            }
        }
    }

    println!("{}", reachable.iter().sum::<u64>());
}
