// Well it was destined to happen anyway...
// We have come to our first palindrome question.
//
// Question -> Given a string check if it palindrome or not. Simple!! Right!!
//

use std::io::{self, Write};

fn main() {
    let stdin = io::stdin();
    let mut input = String::new();
    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let s = input.trim().as_bytes();
        let n = s.len();
        let mut flag = 0;
        for i in 0..(n / 2) {
            if s[i] != s[n - 1 - i] {
                flag = flag + 1;
                break;
            }
        }
        if flag == 0 {
            println!("YES");
        } else {
            println!("NO");
        }
    }
}
