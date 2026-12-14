//! A classic array manipulation problem to set things off.
//! Question -> Given the size and elements of an array, find the most repeated element and its count.
//!
//! Example ->
//! Input -> 5                     | Output -> 2 [1,2]
//!          1 1 2 2 3             |
//! Input -> 6                     | Output -> 1 [3]
//!          1,2,3,3,4,5           |
//!
use std::collections::HashMap;
use std::io::{self, Write};

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();
    let mut size = String::new();

    let mut map: HashMap<u64, usize> = HashMap::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        size = input.trim().parse().unwrap();
    }

    input.clear();

    if stdin.read_line(&mut input).is_ok() {
        for item in input.split([' ', ',']).filter(|s| !s.trim().is_empty()) {
            if let Ok(num) = item.trim().parse::<u64>() {
                *map.entry(num).or_insert(0) += 1;
            }
        }

        let max_freq = map.values().max().unwrap_or(&0);
        let max_freqs = map.values().filter(|x| *x == max_freq).count();
        println!("{size} {max_freqs}");
    }
}
