//! Now we can pick up type convertion.
//! Lets go with String or &str to Int and vice versa. As well as String Concanetation. Don't forget the concatenation!!!
//!
//! Question -> Given an array of number. Concatenate the last digit of the numbers to get a new number and check
//! if it divisible by 10.
//!
//! Input ->                        | Output ->
//! 5                               | No
//! 85 25 65 21 84                  | Explanation -> 55514 is not divisible by 10.

use std::io::{self, Write};

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let num: usize = input.trim().parse().unwrap();
        input.clear();
        if stdin.read_line(&mut input).is_ok() {
            let arr: Vec<u64> = input
                .trim()
                .split_whitespace()
                .filter_map(|s| s.parse().ok())
                .collect();
            if arr[num - 1] % 10 == 0 {
                println!("Yes");
            } else {
                println!("No");
            }
        }
    }
}
