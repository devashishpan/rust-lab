// A simple conditioned input loop.
// Stop when you get a 9 from stdin.
//

use std::io::{self, Write};

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    let mut n: u64;
    loop {
        if stdin.read_line(&mut input).is_ok() {
            n = input.trim().parse().unwrap();
            if n == 9 {
                break;
            }
            println!("{n}");
        }
        input.clear();
    }
}
