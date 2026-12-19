// Lets count how many multiples of a number is between a given range.
//
// Input ->
// 1 10 1
//
// Output ->
// 10

use std::io::{self, Write};

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let nums: Vec<_> = input.trim().split(" ").collect();
        let r = nums[1].parse::<u64>().unwrap();
        let l = nums[0].parse::<u64>().unwrap();
        let k = nums[2].parse::<u64>().unwrap();
        if r - l < k {
            println!("0");
        } else {
            println!("{}", ((r - l) / k) + 1);
        }
    }
}
