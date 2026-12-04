use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let chars: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    let mut total = 0;

    let n = chars.len();

    for k in 1..=n {
        let mut pattern = vec!['?'; k];
        let mut valid = true;

        for (i, &ch) in chars.iter().enumerate() {
            if ch == '?' {
                continue;
            }

            let j = i % k;

            if pattern[j] == '?' {
                pattern[j] = ch;
            } else if pattern[j] != ch {
                valid = false;
                break;
            }
        }
        if valid {
            total += k;
            break;
        }
    }

    println!("{total}");
}
