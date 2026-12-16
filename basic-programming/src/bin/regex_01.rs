// Now here's a regex problem.....Not much to say... Just don't ask about the regex pattern....
// Some things are better left unsaid...
//
//
//
//
//
//
use regex::Regex;
use std::io::{self, Write};

fn main() {
    let re = Regex::new(
        r"^(?:[13579]{2}|[02468]{2})[B-DF-HJ-NP-TV-XZ](?:[13579]{3}|[02468]{3})-(?:[13579]{2}|[02468]{2})$",
    )
    .unwrap();

    let stdin = io::stdin();
    let mut input = String::new();

    io::stdout().flush().unwrap();

    if stdin.read_line(&mut input).is_ok() {
        let s: &str = input.trim();
        if re.is_match(s) {
            println!("valid");
        } else {
            println!("invalid");
        }
    }

    println!("{}", re.is_match("22X282-68")); // true
    println!("{}", re.is_match("12X234-56")); // false
}
