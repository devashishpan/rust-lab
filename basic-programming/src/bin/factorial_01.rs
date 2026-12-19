// Here's a Question we all have encountered many times.
// But this time we will use a function in rust.
// Question -> Find factorial of a given number.
//
// Input ->
// 5
// Output ->
// 120
//

use std::io::{self, Write};

fn fact(num: u64) -> u64 {
    if num == 0 {
        1
    } else if num == 1 {
        1
    } else {
        fact(num - 1) * num
    }
}

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let n = input.trim().parse().unwrap();
        println!("{}", fact(n));
    }
}
