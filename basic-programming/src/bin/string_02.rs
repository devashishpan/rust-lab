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
            let mut temp = String::new();
            for i in 0..num {
                let last_digit = char::from_digit((arr[i] % 10) as u32, 10).unwrap();
                temp.push(last_digit);
            }
            let final_num: usize = temp.parse().unwrap();
            if final_num % 10 == 0 {
                println!("Yes, {final_num} is divisible by 10.");
            } else {
                println!("No, {final_num} is not divisible by 10.");
            }
            // println!("{final_num} is divisible by 10.");
        }
    }
}
