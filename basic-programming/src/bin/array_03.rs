// Now mapping digits to array and then givening the output in a specific manner..
// Seems like a mouthful but it is what it is...

use std::io::{self, Write};

fn main() {
    let int_map = [6, 2, 5, 5, 4, 5, 6, 3, 7, 6];
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let cases: usize = input.trim().parse().unwrap();
        for _i in 0..cases {
            input.clear();
            if stdin.read_line(&mut input).is_ok() {
                let num = input.trim();
                let sticks: usize = num
                    .chars()
                    .filter_map(|c| c.to_digit(10))
                    .filter_map(|idx| int_map.get(idx as usize))
                    .sum();
                if sticks == 0 {
                    println!("111");
                } else {
                    let n = sticks / 2;
                    if sticks % 2 == 0 {
                        let a = vec!["1"; n];
                        println!("{}", a.join(""))
                    } else {
                        let a = vec!["1"; n - 1];
                        println!("7{}", a.join(""));
                    }
                }
            }
        }
    }
}
